//! Story tva1-4a (AC-4, AC-5, AC-7) — la ligne d'écriture codée et le code TVA
//! par défaut d'un compte, **par HTTP** :
//!
//! - `POST` / `PUT /journal-entries` : l'objet `vat` d'une ligne, rendu en
//!   réponse (omis sans TVA) ; refus de forme `400 VALIDATION_ERROR`
//!   (`details.line`), `422` d'axum pour un `codeId` ou un `group` non entier,
//!   `400 VAT_ROLE_DEFERRED_NOT_SUPPORTED` ; doublons qui ignorent la TVA ;
//! - `POST /journal-entries/conversions` : `vat` refusé avant toute analyse,
//!   `400` de l'extracteur pour un `vat` de mauvaise forme ;
//! - `/accounts` : `defaultVatCodeId` (absent = inchangé, `null` = retiré,
//!   omis de la réponse sans défaut), ses refus et `VAT_DEFAULT_ON_VAT_ACCOUNT` ;
//! - `/vat-codes` : `inUse` vrai et `409 VAT_CODE_IN_USE` pour un code porté par
//!   une ligne ou par un défaut.
//!
//! Fixtures fictives.

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::TimeDelta;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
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

async fn setup(pool: &MySqlPool) -> Ctx {
    let seeded = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
    // Story tva1-4b (rang 6) : la ligne de TVA des écritures de ce fichier est
    // sur 1100, qui porte donc le rôle d'impôt préalable.
    sqlx::query("UPDATE accounts SET role = 'VatRecoverable' WHERE id = ?")
        .bind(seeded.accounts["1100"])
        .execute(pool)
        .await
        .expect("rôle de 1100");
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
    }
}

async fn envoyer(
    c: &Ctx,
    methode: reqwest::Method,
    chemin: &str,
    corps: Option<Value>,
) -> (u16, Value) {
    let mut req = c
        .client
        .request(methode, format!("{}{chemin}", c.base_url))
        .bearer_auth(&c.admin);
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

async fn post(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::POST, chemin, Some(corps)).await
}

async fn put(c: &Ctx, chemin: &str, corps: Value) -> (u16, Value) {
    envoyer(c, reqwest::Method::PUT, chemin, Some(corps)).await
}

fn code_erreur(b: &Value) -> &str {
    b["error"]["code"].as_str().unwrap_or("")
}

/// Code TVA de la société ; rend son identifiant. **Hors champ** (genre
/// `outside`, chiffre 900, sans catégorie) depuis la Story tva1-4b : la société
/// de ces tests n'est pas assujettie, et les contrôles de fond refusent un code
/// imposable hors assujettissement (rang 3) — ce fichier éprouve le transport,
/// non les contrôles (`journal_entries_vat_e2e.rs`).
async fn code_tva(pool: &MySqlPool, company_id: i64, code: &str) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, valid_effective, \
         valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, ?, 'Libellé', 'outside', 900, TRUE, TRUE, TRUE) RETURNING id",
    )
    .bind(company_id)
    .bind(code)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Une écriture à trois lignes ; `vat` de la ligne 2 (rang 2) donné.
fn ecriture(c: &Ctx, description: &str, vat_base: Value, vat_tax: Value) -> Value {
    let a = &c.seeded.accounts;
    let mut l1 = json!({ "accountId": a["4000"], "debit": "100.00", "credit": "0" });
    let mut l2 = json!({ "accountId": a["1100"], "debit": "8.10", "credit": "0" });
    if !vat_base.is_null() {
        l1["vat"] = vat_base;
    }
    if !vat_tax.is_null() {
        l2["vat"] = vat_tax;
    }
    json!({
        "entryDate": "2026-03-02",
        "journal": "OD",
        "description": description,
        "lines": [l1, l2, { "accountId": a["1000"], "debit": "0", "credit": "108.10" }],
    })
}

// ---------------------------------------------------------------------------
// Écritures (AC-5)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_ecriture_codee_se_saisit_et_se_relit(pool: MySqlPool) {
    let c = setup(&pool).await;
    let x = code_tva(&pool, c.seeded.company_id, "X").await;
    let (s, e) = post(
        &c,
        "/api/v1/journal-entries",
        ecriture(
            &c,
            "codée",
            json!({ "codeId": x, "role": "base", "group": 1 }),
            json!({ "codeId": x, "role": "tax", "group": 1, "baseAmount": "100" }),
        ),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    assert_eq!(
        e["lines"][0]["vat"],
        json!({ "codeId": x, "role": "base", "group": 1 })
    );
    assert_eq!(
        e["lines"][1]["vat"],
        json!({ "codeId": x, "role": "tax", "group": 1, "baseAmount": "100.0000" })
    );
    assert!(e["lines"][2].get("vat").is_none(), "{e}");

    // Le `PUT` qui reprend les lignes sans `vat` les écrit sans code.
    let id = e["id"].as_i64().unwrap();
    let mut corps = ecriture(&c, "codée", Value::Null, Value::Null);
    corps["version"] = e["version"].clone();
    let (s, m) = put(&c, &format!("/api/v1/journal-entries/{id}"), corps).await;
    assert_eq!(s, 200, "{m}");
    assert!(
        m["lines"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l.get("vat").is_none()),
        "{m}"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_refus_de_forme_de_vat(pool: MySqlPool) {
    let c = setup(&pool).await;
    let x = code_tva(&pool, c.seeded.company_id, "X").await;
    let refus = |b: &Value, champ: &str| {
        assert_eq!(code_erreur(b), "VALIDATION_ERROR", "{b}");
        assert_eq!(b["error"]["details"]["line"], 2, "{b}");
        assert!(
            b["error"]["message"]
                .as_str()
                .unwrap()
                .contains(&format!("lines[1].vat.{champ}")),
            "{b}"
        );
    };
    for (vat, champ) in [
        (
            json!({ "codeId": x, "role": "tax", "group": 40000 }),
            "group",
        ),
        (json!({ "codeId": x, "role": "tax", "group": 0 }), "group"),
        (json!({ "codeId": x, "role": "tax" }), "group"),
        (json!({ "role": "tax", "group": 1 }), "codeId"),
        (json!({ "codeId": x, "group": 1 }), "role"),
        (json!({ "codeId": x, "role": "Tax", "group": 1 }), "role"),
        (
            json!({ "codeId": x, "role": "tax", "group": 1, "baseAmount": "1000000000000000" }),
            "baseAmount",
        ),
        (
            json!({ "codeId": x, "role": "tax", "group": 1, "baseAmount": "0" }),
            "baseAmount",
        ),
        (
            json!({ "codeId": x, "role": "base", "group": 1, "baseAmount": "5" }),
            "baseAmount",
        ),
    ] {
        let (s, b) = post(
            &c,
            "/api/v1/journal-entries",
            ecriture(&c, "f", Value::Null, vat),
        )
        .await;
        assert_eq!(s, 400, "{b}");
        refus(&b, champ);
    }
    // Rôle différé : son code, au POST comme au PUT.
    for role in ["base_deferred", "tax_deferred"] {
        let vat = json!({ "codeId": x, "role": role, "group": 1 });
        let (s, b) = post(
            &c,
            "/api/v1/journal-entries",
            ecriture(&c, "d", Value::Null, vat),
        )
        .await;
        assert_eq!(
            (s, code_erreur(&b)),
            (400, "VAT_ROLE_DEFERRED_NOT_SUPPORTED"),
            "{b}"
        );
        assert_eq!(b["error"]["details"]["line"], 2, "{b}");
    }
    let (s, e) = post(
        &c,
        "/api/v1/journal-entries",
        ecriture(&c, "base", Value::Null, Value::Null),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    let id = e["id"].as_i64().unwrap();
    let mut corps = ecriture(
        &c,
        "base",
        Value::Null,
        json!({ "codeId": x, "role": "tax_deferred", "group": 1 }),
    );
    corps["version"] = e["version"].clone();
    let (s, b) = put(&c, &format!("/api/v1/journal-entries/{id}"), corps).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_ROLE_DEFERRED_NOT_SUPPORTED"),
        "{b}"
    );

    // Un `codeId` ou un `group` qui n'est pas un entier JSON, un `role` ou un
    // `baseAmount` qui est un nombre et non une chaîne, un `vat` qui n'est pas
    // un objet : 422 d'axum, au POST comme au PUT (revue de code P1, L1).
    for vat in [
        json!({ "codeId": x, "role": "tax", "group": "1" }),
        json!({ "codeId": "x", "role": "tax", "group": 1 }),
        json!({ "codeId": x, "role": 5, "group": 1 }),
        json!({ "codeId": x, "role": "tax", "group": 1, "baseAmount": 100 }),
        json!("x"),
    ] {
        let (s, b) = post(
            &c,
            "/api/v1/journal-entries",
            ecriture(&c, "t", Value::Null, vat.clone()),
        )
        .await;
        assert_eq!(s, 422, "{b}");
        let mut corps = ecriture(&c, "base", Value::Null, vat);
        corps["version"] = e["version"].clone();
        let (s, b) = put(&c, &format!("/api/v1/journal-entries/{id}"), corps).await;
        assert_eq!(s, 422, "{b}");
    }
}

/// AC-5 (C-4-9) — deux écritures qui ne diffèrent que par le code restent des
/// doublons probables.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_doublon_ignore_la_tva(pool: MySqlPool) {
    let c = setup(&pool).await;
    let x = code_tva(&pool, c.seeded.company_id, "X").await;
    let (s, b) = post(
        &c,
        "/api/v1/journal-entries",
        ecriture(&c, "dbl", Value::Null, Value::Null),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let (s, b) = post(
        &c,
        "/api/v1/journal-entries",
        ecriture(
            &c,
            "dbl",
            json!({ "codeId": x, "role": "base", "group": 1 }),
            Value::Null,
        ),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (409, "JOURNAL_ENTRY_PROBABLE_DUPLICATE"),
        "{b}"
    );
}

/// AC-5 (C-4a-v1-1, C-4a-p2-3) — la conversion refuse `vat` avant toute
/// analyse (`details.entry`, `details.line`), et le `400` de l'extracteur
/// couvre un `vat` de mauvaise forme. Le même corps sans `vat` passe le
/// contrôle (il est refusé plus loin, pour un autre motif).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_conversion_refuse_vat(pool: MySqlPool) {
    let c = setup(&pool).await;
    let x = code_tva(&pool, c.seeded.company_id, "X").await;
    let corps = |vat: Option<Value>| {
        let mut e2 = ecriture(&c, "conv 2", Value::Null, Value::Null);
        if let Some(v) = vat {
            e2["lines"][1]["vat"] = v;
        }
        json!({ "entries": [ecriture(&c, "conv 1", Value::Null, Value::Null), e2] })
    };
    // Même une forme invalide (rôle inconnu, groupe hors bornes) rend le refus
    // de la conversion : aucun contrôle de forme ne le précède.
    let (s, b) = post(
        &c,
        "/api/v1/journal-entries/conversions",
        corps(Some(json!({ "codeId": x, "role": "nimporte", "group": 0 }))),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{b}");
    assert_eq!(b["error"]["details"]["entry"], 2, "{b}");
    assert_eq!(b["error"]["details"]["line"], 2, "{b}");
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap()
            .contains("lines[1].vat"),
        "{b}"
    );
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM journal_entries")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 0, "rien n'est écrit");

    // Un `vat.codeId` non entier : `400` de l'extracteur `ConversionBody`.
    let (s, b) = post(
        &c,
        "/api/v1/journal-entries/conversions",
        corps(Some(json!({ "codeId": "x", "role": "base", "group": 1 }))),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{b}");
    assert!(b["error"]["details"].get("entry").is_none(), "{b}");

    // Sans `vat`, le corps passe ce contrôle : le refus vient d'ailleurs.
    let (s, b) = post(&c, "/api/v1/journal-entries/conversions", corps(None)).await;
    assert_eq!(s / 100, 4, "{b}");
    assert!(
        !b["error"]["message"]
            .as_str()
            .unwrap_or("")
            .contains(".vat"),
        "{b}"
    );
}

// ---------------------------------------------------------------------------
// Comptes (AC-4)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_defaut_d_un_compte_par_l_api(pool: MySqlPool) {
    let c = setup(&pool).await;
    let x = code_tva(&pool, c.seeded.company_id, "X").await;

    // Création avec défaut : rendu ; sans défaut : clé absente.
    let (s, a) = post(
        &c,
        "/api/v1/accounts",
        json!({ "number": "3200", "name": "Ventes 8.1", "accountType": "Revenue", "defaultVatCodeId": x }),
    )
    .await;
    assert_eq!(s, 201, "{a}");
    assert_eq!(a["defaultVatCodeId"], x, "{a}");
    let (s, sans) = post(
        &c,
        "/api/v1/accounts",
        json!({ "number": "3201", "name": "Ventes", "accountType": "Revenue" }),
    )
    .await;
    assert_eq!(s, 201, "{sans}");
    assert!(sans.get("defaultVatCodeId").is_none(), "{sans}");

    // Code inconnu : 400 VALIDATION_ERROR nommant le champ.
    let (s, b) = post(
        &c,
        "/api/v1/accounts",
        json!({ "number": "3202", "name": "X", "accountType": "Revenue", "defaultVatCodeId": x + 1000 }),
    )
    .await;
    assert_eq!((s, code_erreur(&b)), (400, "VALIDATION_ERROR"), "{b}");
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap()
            .contains("defaultVatCodeId"),
        "{b}"
    );

    // Compte de TVA à la création : sans `details`.
    let (s, b) = post(
        &c,
        "/api/v1/accounts",
        json!({ "number": "2201", "name": "TVA due différée", "accountType": "Liability",
                "role": "VatPayableDeferred", "defaultVatCodeId": x }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_DEFAULT_ON_VAT_ACCOUNT"),
        "{b}"
    );
    assert!(b["error"].get("details").is_none(), "{b}");

    // Story 81-1c (AC-6) : les rôles de TVA étrangère se posent par l'API (non
    // singletons : deux comptes actifs du même rôle), sans code par défaut.
    for (numero, role) in [
        ("2210", "ForeignVatPayable"),
        ("1175", "ForeignVatRecoverable"),
        ("1176", "ForeignVatRecoverable"),
    ] {
        let (s, b) = post(
            &c,
            "/api/v1/accounts",
            json!({ "number": numero, "name": "TVA étrangère", "accountType": "Asset",
                    "role": role }),
        )
        .await;
        assert_eq!(s, 201, "{b}");
        assert_eq!(b["role"], role, "{b}");
    }
    let (s, b) = post(
        &c,
        "/api/v1/accounts",
        json!({ "number": "2211", "name": "TVA étrangère due", "accountType": "Liability",
                "role": "ForeignVatPayable", "defaultVatCodeId": x }),
    )
    .await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_DEFAULT_ON_VAT_ACCOUNT"),
        "{b}"
    );

    // Modification : absent = inchangé.
    let id = a["id"].as_i64().unwrap();
    let base = |nom: &str, version: &Value| json!({ "name": nom, "accountType": "Revenue", "role": null, "postable": true, "version": version });
    let (s, m) = put(
        &c,
        &format!("/api/v1/accounts/{id}"),
        base("Renommé", &a["version"]),
    )
    .await;
    assert_eq!(s, 200, "{m}");
    assert_eq!(m["defaultVatCodeId"], x, "{m}");

    // Rôle de TVA sur un compte qui porte un défaut : `details.accountId`.
    let mut tva = base("TVA", &m["version"]);
    tva["accountType"] = json!("Liability");
    tva["role"] = json!("VatRecoverableDeferred");
    let (s, b) = put(&c, &format!("/api/v1/accounts/{id}"), tva).await;
    assert_eq!(
        (s, code_erreur(&b)),
        (400, "VAT_DEFAULT_ON_VAT_ACCOUNT"),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["accountId"], id, "{b}");

    // `null` = retiré : la clé disparaît de la réponse.
    let mut retrait = base("Renommé", &m["version"]);
    retrait["defaultVatCodeId"] = Value::Null;
    let (s, m) = put(&c, &format!("/api/v1/accounts/{id}"), retrait).await;
    assert_eq!(s, 200, "{m}");
    assert!(m.get("defaultVatCodeId").is_none(), "{m}");
}

// ---------------------------------------------------------------------------
// Emplois d'un code (AC-7)
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_code_porte_par_une_ligne_ou_un_defaut_est_employe(pool: MySqlPool) {
    let c = setup(&pool).await;
    let x = code_tva(&pool, c.seeded.company_id, "X").await;
    let y = code_tva(&pool, c.seeded.company_id, "Y").await;
    let (s, e) = post(
        &c,
        "/api/v1/journal-entries",
        ecriture(
            &c,
            "emploi",
            json!({ "codeId": x, "role": "base", "group": 1 }),
            Value::Null,
        ),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    sqlx::query("UPDATE accounts SET default_vat_code_id = ? WHERE id = ?")
        .bind(y)
        .bind(c.seeded.accounts["3000"])
        .execute(&pool)
        .await
        .unwrap();

    let (s, liste) = envoyer(&c, reqwest::Method::GET, "/api/v1/vat-codes", None).await;
    assert_eq!(s, 200, "{liste}");
    for id in [x, y] {
        let code = liste
            .as_array()
            .or_else(|| liste["items"].as_array())
            .unwrap()
            .iter()
            .find(|v| v["id"] == id)
            .unwrap_or_else(|| panic!("code {id} absent : {liste}"))
            .clone();
        assert_eq!(code["inUse"], true, "{code}");
        let (s, b) = envoyer(
            &c,
            reqwest::Method::DELETE,
            &format!("/api/v1/vat-codes/{id}"),
            Some(json!({ "version": code["version"] })),
        )
        .await;
        assert_eq!((s, code_erreur(&b)), (409, "VAT_CODE_IN_USE"), "{b}");
        assert_eq!(b["error"]["details"]["id"], id, "{b}");
        // Les champs structurants d'un code employé sont figés : le chiffre du
        // formulaire d'un code porté par une ligne ou par un défaut de compte
        // ne change plus (revue de code P1, L5).
        let mut autre = code.clone();
        autre["formBox"] = json!(910);
        let (s, b) = envoyer(
            &c,
            reqwest::Method::PUT,
            &format!("/api/v1/vat-codes/{id}"),
            Some(autre),
        )
        .await;
        assert_eq!((s, code_erreur(&b)), (409, "VAT_CODE_IN_USE"), "{b}");
    }
}
