//! Story 82-2a — `PATCH /api/v1/journal-entries/{id}/line-attributes`, **par
//! HTTP** :
//!
//! - rôles et clés (AC-1) : Administrateur et Comptable en session, clé
//!   `read-write` ; Consultation et clé `read` → `403` ;
//! - forme du corps (AC-1) : champs étrangers nommés, `description` `null`,
//!   vide, trop longue, rien à demander, `lineId` absent ou en double, élément
//!   vide, forme de `vat` (rôle différé compris), corps mal typé ;
//! - `lineId` étranger, écriture d'une autre société (`404`), et les **deux sens
//!   de `details.line`** (rang dans la requête, rang dans l'écriture) ;
//! - réponse (AC-2) : mêmes `id` de lignes, `version`, `warnings` omis, rien à
//!   faire ;
//! - l'accusé (AC-5) : Administrateur en session (`409` puis `200`),
//!   Administrateur par clé et Comptable (`403`), `details` ;
//! - les contrôles de TVA (AC-6) : un refus par famille, par méthode et
//!   statut, l'exception du rang 2, un avertissement (réponse et audit), la
//!   contre-passation recodée, le libellé seul qui ne juge pas la TVA, une
//!   écriture scindée recodée ; isolation entre sociétés.
//!
//! Les codes TVA sont créés par les tests (genre, catégorie, validité par
//! méthode) : aucun code du jeu suisse n'est nommé. Fixtures fictives.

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
    let admin = login(&client, &base_url, "admin", TEST_ADMIN_PASSWORD).await;
    Ctx {
        seeded,
        base_url,
        client,
        admin,
        tva_due,
        impot_prealable,
    }
}

async fn login(client: &reqwest::Client, base_url: &str, user: &str, password: &str) -> String {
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
        .unwrap_or_else(|| panic!("jeton de {user} : {body}"))
        .to_string()
}

/// Un utilisateur du rôle donné, connecté par l'API ; rend son jeton.
async fn utilisateur(pool: &MySqlPool, c: &Ctx, nom: &str, role: Role) -> String {
    let mdp = format!("{nom}-mot-de-passe");
    users::create(
        pool,
        NewUser {
            username: nom.into(),
            password_hash: hash_password(&mdp).unwrap(),
            role,
            active: true,
            company_id: c.seeded.company_id,
            email: None,
        },
    )
    .await
    .unwrap();
    login(&c.client, &c.base_url, nom, &mdp).await
}

/// Une clé d'API de l'Administrateur, de la portée donnée.
async fn cle(pool: &MySqlPool, c: &Ctx, scope: ApiKeyScope) -> String {
    let (cle, key_hash) = kesh_api::auth::api_key::generate_pat();
    let mut tx = pool.begin().await.unwrap();
    api_keys::create_in_tx(
        &mut tx,
        NewApiKey {
            company_id: c.seeded.company_id,
            created_by_user_id: c.seeded.admin_user_id,
            name: format!("clé {}", scope.as_str()),
            key_hash,
            scope,
            expires_at: None,
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    cle
}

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
    envoyer_avec(
        c,
        &c.admin,
        reqwest::Method::POST,
        "/api/v1/journal-entries",
        Some(corps),
    )
    .await
}

async fn patch_avec(c: &Ctx, jeton: &str, id: i64, corps: Value) -> (u16, Value) {
    envoyer_avec(
        c,
        jeton,
        reqwest::Method::PATCH,
        &format!("/api/v1/journal-entries/{id}/line-attributes"),
        Some(corps),
    )
    .await
}

async fn patch(c: &Ctx, id: i64, corps: Value) -> (u16, Value) {
    patch_avec(c, &c.admin, id, corps).await
}

async fn get(c: &Ctx, id: i64) -> Value {
    let (s, b) = envoyer_avec(
        c,
        &c.admin,
        reqwest::Method::GET,
        &format!("/api/v1/journal-entries/{id}"),
        None,
    )
    .await;
    assert_eq!(s, 200, "{b}");
    b
}

fn code_erreur(b: &Value) -> &str {
    b["error"]["code"].as_str().unwrap_or("")
}

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Un code TVA de la société : genre, catégorie, validité (effective, TDFN,
/// forfaitaire), part déductible ; rend son identifiant.
async fn code(
    pool: &MySqlPool,
    company_id: i64,
    nom: &str,
    kind: &str,
    (eff, tdfn, forfait): (bool, bool, bool),
    deductible: &str,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, deductible_pct) \
         VALUES (?, ?, 'Libellé', ?, 'normal', ?, ?, ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(nom)
    .bind(kind)
    .bind(eff)
    .bind(tdfn)
    .bind(forfait)
    .bind(deductible)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Un code de vente valide en effective seulement.
async fn vente(pool: &MySqlPool, c: &Ctx, nom: &str) -> i64 {
    code(
        pool,
        c.seeded.company_id,
        nom,
        "sale",
        (true, false, false),
        "100",
    )
    .await
}

/// Inscrit la société de `du` à `au` et règle les années données.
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

/// Inscrite dès 2021 ; seule 2026 est réglée, à la méthode donnée.
async fn assujettie_2026(pool: &MySqlPool, c: &Ctx, methode: VatMethod) {
    inscrire(
        pool,
        c.seeded.company_id,
        d(2021, 1, 1),
        None,
        &[(2026, methode)],
    )
    .await;
}

fn vat(code_id: i64, role: &str, group: i64) -> Value {
    json!({ "codeId": code_id, "role": role, "group": group })
}

/// Une vente de 108.10 **sans TVA** à la date donnée : débiteur 1100, produit
/// 3000 (100.00), TVA due (8.10). Rend `(id, version, [ids des lignes])`.
async fn vente_sans_code(c: &Ctx, date: &str) -> (i64, i64, Vec<i64>) {
    let a = &c.seeded.accounts;
    let (s, e) = post(
        c,
        json!({
            "entryDate": date, "journal": "OD", "description": "Vente à coder",
            "lines": [
                { "accountId": a["1100"], "debit": "108.10", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "100.00" },
                { "accountId": c.tva_due, "debit": "0", "credit": "8.10" },
            ],
        }),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    ids(&e)
}

fn ids(e: &Value) -> (i64, i64, Vec<i64>) {
    (
        e["id"].as_i64().unwrap(),
        e["version"].as_i64().unwrap(),
        e["lines"]
            .as_array()
            .unwrap()
            .iter()
            .map(|l| l["id"].as_i64().unwrap())
            .collect(),
    )
}

/// Le corps qui code la vente : base sur le produit, TVA sur la TVA due.
fn coder(version: i64, lignes: &[i64], x: i64) -> Value {
    json!({
        "version": version,
        "lines": [
            { "lineId": lignes[1], "vat": vat(x, "base", 1) },
            { "lineId": lignes[2], "vat": vat(x, "tax", 1) },
        ],
    })
}

async fn audits(pool: &MySqlPool, entity_id: i64) -> Vec<Value> {
    let lignes: Vec<String> = sqlx::query_scalar(
        "SELECT CAST(details_json AS CHAR) FROM audit_log \
         WHERE action = 'journal_entry.line_attributes_changed' AND entity_id = ? ORDER BY id",
    )
    .bind(entity_id)
    .fetch_all(pool)
    .await
    .unwrap();
    lignes
        .iter()
        .map(|t| serde_json::from_str(t).unwrap())
        .collect()
}

#[track_caller]
fn refus(s: u16, b: &Value, statut: u16, code: &str) {
    assert_eq!((s, code_erreur(b)), (statut, code), "{b}");
}

#[track_caller]
fn refus_ligne(s: u16, b: &Value, code: &str, line: i64) {
    refus(s, b, 400, code);
    assert_eq!(b["error"]["details"]["line"], line, "{b}");
}

// ---------------------------------------------------------------------------
// AC-1, AC-2 — rôles, réponse, rien à faire
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_geste_code_une_ecriture_en_place(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2026(&pool, &c, VatMethod::Effective).await;
    let x = vente(&pool, &c, "V1").await;
    let (id, version, lignes) = vente_sans_code(&c, "2026-03-02").await;

    let (s, e) = patch(&c, id, coder(version, &lignes, x)).await;
    assert_eq!(s, 200, "{e}");
    assert_eq!(ids(&e), (id, version + 1, lignes.clone()), "mêmes lignes");
    assert_eq!(
        e["lines"][1]["vat"],
        json!({ "codeId": x, "role": "base", "group": 1 })
    );
    assert!(e["lines"][0].get("vat").is_none());
    assert!(
        e.get("warnings").is_none(),
        "sans écart, pas de warnings : {e}"
    );
    // La réponse égale la lecture.
    let relue = get(&c, id).await;
    for (k, v) in e.as_object().unwrap() {
        assert_eq!(v, &relue[k], "clé {k}");
    }
    let a = audits(&pool, id).await;
    assert_eq!(a.len(), 1);
    assert_eq!(a[0]["closedPeriodsAcknowledged"], false);

    // Rien à faire : même code, même libellé (après trim) → 200, rien d'écrit.
    let mut corps = coder(version + 1, &lignes, x);
    corps["description"] = json!("  Vente à coder ");
    let (s, n) = patch(&c, id, corps).await;
    assert_eq!(s, 200, "{n}");
    assert_eq!(n["version"], version + 1, "version inchangée");
    assert!(n.get("warnings").is_none());
    assert_eq!(audits(&pool, id).await.len(), 1, "aucun audit");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn roles_et_cles(pool: MySqlPool) {
    let c = setup(&pool).await;
    let (id, mut version, _) = vente_sans_code(&c, "2026-03-02").await;
    let comptable = utilisateur(&pool, &c, "comptable", Role::Comptable).await;
    let lecteur = utilisateur(&pool, &c, "lecteur", Role::Consultation).await;
    let lecture = cle(&pool, &c, ApiKeyScope::Read).await;
    let ecriture = cle(&pool, &c, ApiKeyScope::ReadWrite).await;

    for (jeton, nom) in [(&lecteur, "consultation"), (&lecture, "clé read")] {
        let (s, b) = patch_avec(
            &c,
            jeton,
            id,
            json!({ "version": version, "description": "Refusé" }),
        )
        .await;
        assert_eq!(s, 403, "{nom} : {b}");
    }
    for (jeton, nom) in [(&comptable, "comptable"), (&ecriture, "clé read-write")] {
        let (s, b) = patch_avec(
            &c,
            jeton,
            id,
            json!({ "version": version, "description": format!("Par {nom}") }),
        )
        .await;
        assert_eq!(s, 200, "{nom} : {b}");
        version = b["version"].as_i64().unwrap();
    }
    // L'audit de la clé porte la clé (`actor_type = 'api_key'`).
    let type_acteur: String = sqlx::query_scalar(
        "SELECT actor_type FROM audit_log \
         WHERE action = 'journal_entry.line_attributes_changed' AND entity_id = ? \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(type_acteur, "api_key");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_version_perimee_et_une_ecriture_d_une_autre_societe(pool: MySqlPool) {
    let c = setup(&pool).await;
    let (id, version, _) = vente_sans_code(&c, "2026-03-02").await;
    let (s, b) = patch(
        &c,
        id,
        json!({ "version": version - 1, "description": "x" }),
    )
    .await;
    refus(s, &b, 409, "OPTIMISTIC_LOCK_CONFLICT");
    let (s, b) = patch(&c, id + 9999, json!({ "version": 1, "description": "x" })).await;
    refus(s, &b, 404, "NOT_FOUND");
    // Une écriture d'une autre société : 404, jamais 403.
    let etrangere = ecriture_d_une_autre_societe(&pool).await;
    let (s, b) = patch(&c, etrangere, json!({ "version": 1, "description": "x" })).await;
    refus(s, &b, 404, "NOT_FOUND");
}

/// Une autre société, son exercice, deux comptes et une écriture ; rend
/// l'identifiant de l'écriture.
async fn ecriture_d_une_autre_societe(pool: &MySqlPool) -> i64 {
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(pool)
    .await
    .unwrap();
    let exercice: i64 = sqlx::query_scalar(
        "INSERT INTO fiscal_years (company_id, name, start_date, end_date, status) \
         VALUES (?, 'Exercice', '2026-01-01', '2026-12-31', 'Open') RETURNING id",
    )
    .bind(autre)
    .fetch_one(pool)
    .await
    .unwrap();
    let mut comptes = Vec::new();
    for (numero, typ) in [("1000", "Asset"), ("3000", "Revenue")] {
        comptes.push(
            sqlx::query_scalar::<_, i64>(
                "INSERT INTO accounts (company_id, number, name, account_type) \
                 VALUES (?, ?, 'Compte', ?) RETURNING id",
            )
            .bind(autre)
            .bind(numero)
            .bind(typ)
            .fetch_one(pool)
            .await
            .unwrap(),
        );
    }
    let ligne =
        |account_id: i64, debit: &str, credit: &str| kesh_db::entities::NewJournalEntryLine {
            account_id,
            debit: debit.parse().unwrap(),
            credit: credit.parse().unwrap(),
            project_id: None,
            foreign: None,
            vat: None,
        };
    let admin: i64 = sqlx::query_scalar("SELECT id FROM users ORDER BY id LIMIT 1")
        .fetch_one(pool)
        .await
        .unwrap();
    journal_entries::create(
        pool,
        exercice,
        Acteur::utilisateur(admin),
        kesh_db::entities::NewJournalEntry {
            company_id: autre,
            entry_date: d(2026, 3, 2),
            journal: kesh_db::entities::journal_entry::Journal::OD,
            description: "Étrangère".into(),
            project_id: None,
            lines: vec![ligne(comptes[0], "10", "0"), ligne(comptes[1], "0", "10")],
        },
    )
    .await
    .expect("écriture d'une autre société")
    .entry
    .id
}

// ---------------------------------------------------------------------------
// AC-1 — forme du corps
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_refus_de_forme(pool: MySqlPool) {
    let c = setup(&pool).await;
    let (id, v, l) = vente_sans_code(&c, "2026-03-02").await;
    let message = |b: &Value| b["error"]["message"].as_str().unwrap_or("").to_string();

    // Champ étranger au corps, puis à un élément : nommé, renvoyé au PUT.
    let (s, b) = patch(&c, id, json!({ "version": v, "entryDate": "2026-03-03" })).await;
    refus(s, &b, 400, "VALIDATION_ERROR");
    assert!(
        message(&b).contains("entryDate") && message(&b).contains("PUT"),
        "{b}"
    );
    for champ in ["debit", "credit", "accountId", "foreign", "lineOrder"] {
        let (s, b) = patch(
            &c,
            id,
            json!({ "version": v, "lines": [ { "lineId": l[0], "projectId": null, champ: "1" } ] }),
        )
        .await;
        refus_ligne(s, &b, "VALIDATION_ERROR", 1);
        assert!(
            message(&b).contains(champ) && message(&b).contains("PUT"),
            "{b}"
        );
    }
    let long = "x".repeat(200);
    let (s, b) = patch(&c, id, json!({ "version": v, long.clone(): 1 })).await;
    refus(s, &b, 400, "VALIDATION_ERROR");
    assert!(!message(&b).contains(&long), "nom tronqué : {b}");

    // `description` : null, vide, trop longue — le message nomme le champ.
    for (corps, motif) in [
        (json!({ "version": v, "description": null }), "null"),
        (json!({ "version": v, "description": "   " }), "obligatoire"),
        (
            json!({ "version": v, "description": "é".repeat(501) }),
            "trop long",
        ),
    ] {
        let (s, b) = patch(&c, id, corps).await;
        refus(s, &b, 400, "VALIDATION_ERROR");
        assert!(message(&b).starts_with("description : "), "{b}");
        assert!(message(&b).contains(motif), "{b}");
    }
    // `lines` : null refusé, même avec un libellé à changer (revue de code
    // P1, L6 : `null` ne vaut pas « absent »).
    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "description": "Libellé corrigé", "lines": null }),
    )
    .await;
    refus(s, &b, 400, "VALIDATION_ERROR");
    assert!(message(&b).starts_with("lines : "), "{b}");
    assert!(message(&b).contains("null"), "{b}");
    // Rien à demander.
    for corps in [
        json!({ "version": v }),
        json!({ "version": v, "lines": [] }),
    ] {
        let (s, b) = patch(&c, id, corps).await;
        refus(s, &b, 400, "VALIDATION_ERROR");
    }
    // Élément : `lineId` absent, en double, ni vat ni projectId.
    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [ { "projectId": null } ] }),
    )
    .await;
    refus_ligne(s, &b, "VALIDATION_ERROR", 1);
    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [
            { "lineId": l[0], "projectId": null }, { "lineId": l[0], "projectId": null } ] }),
    )
    .await;
    refus_ligne(s, &b, "VALIDATION_ERROR", 2);
    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [ { "lineId": l[0] } ] }),
    )
    .await;
    refus_ligne(s, &b, "VALIDATION_ERROR", 1);
    // Forme de `vat` : rôle inconnu, objet partiel (un `vat` posé remplace
    // l'objet entier), rôle différé.
    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [ { "lineId": l[1], "vat": { "codeId": 1, "role": "x", "group": 1 } } ] }),
    )
    .await;
    refus_ligne(s, &b, "VALIDATION_ERROR", 1);
    assert!(message(&b).contains("lines[0].vat.role"), "{b}");
    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [ { "lineId": l[1], "vat": { "role": "tax" } } ] }),
    )
    .await;
    refus_ligne(s, &b, "VALIDATION_ERROR", 1);
    assert!(message(&b).contains("codeId"), "{b}");
    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [ { "lineId": l[1], "projectId": null },
            { "lineId": l[2], "vat": vat(1, "tax_deferred", 1) } ] }),
    )
    .await;
    refus_ligne(s, &b, "VAT_ROLE_DEFERRED_NOT_SUPPORTED", 2);
    // Corps mal typé : le 400 générique de l'extracteur, non le 422 d'Axum.
    for corps in [
        json!({ "version": "3", "description": "x" }),
        json!({ "version": v, "lines": "pas une liste" }),
        json!({ "description": "x" }),
    ] {
        let (s, b) = patch(&c, id, corps).await;
        refus(s, &b, 400, "VALIDATION_ERROR");
    }
    // Rien n'a été écrit.
    assert_eq!(get(&c, id).await["version"], v);
}

/// Les deux sens de `details.line` (AC-1, C-82-2a-p6-1), sur deux requêtes :
/// (i) le second élément désigne la première ligne et porte un `vat` de forme
/// refusée → rang dans la requête (2) ; (ii) la même requête corrigée, refusée
/// au contrôle (`tax` sur un compte qui n'est pas de TVA, rang 6, méthode
/// effective) → rang dans l'écriture (1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_deux_sens_de_details_line(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2026(&pool, &c, VatMethod::Effective).await;
    let x = vente(&pool, &c, "V1").await;
    let (id, v, l) = vente_sans_code(&c, "2026-03-02").await;

    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [
            { "lineId": l[1], "vat": vat(x, "base", 1) },
            { "lineId": l[0], "vat": { "codeId": x, "role": "tax" } } ] }),
    )
    .await;
    refus_ligne(s, &b, "VALIDATION_ERROR", 2);

    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [
            { "lineId": l[1], "vat": vat(x, "base", 1) },
            { "lineId": l[0], "vat": vat(x, "tax", 1) } ] }),
    )
    .await;
    refus_ligne(s, &b, "VAT_TAX_LINE_NOT_ON_VAT_ACCOUNT", 1);

    // Un `lineId` d'une autre écriture : rang dans la requête.
    let (autre, _, la) = vente_sans_code(&c, "2026-03-03").await;
    assert_ne!(autre, id);
    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [
            { "lineId": l[0], "projectId": null }, { "lineId": la[0], "projectId": null } ] }),
    )
    .await;
    refus_ligne(s, &b, "VALIDATION_ERROR", 2);
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap()
            .contains("lines[1].lineId"),
        "{b}"
    );
}

// ---------------------------------------------------------------------------
// AC-5 — l'accusé
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_accuse_de_la_periode_verrouillee(pool: MySqlPool) {
    let c = setup(&pool).await;
    let (id, v, _) = vente_sans_code(&c, "2026-03-02").await;
    sqlx::query("UPDATE companies SET books_locked_through = '2026-03-31' WHERE id = ?")
        .bind(c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    let comptable = utilisateur(&pool, &c, "comptable", Role::Comptable).await;
    let cle_admin = cle(&pool, &c, ApiKeyScope::ReadWrite).await;
    let corps = |ack: bool| json!({ "version": v, "description": "Corrigé", "acknowledgeClosedPeriods": ack });
    for (jeton, nom) in [
        (&comptable, "comptable"),
        (&cle_admin, "clé d'un Administrateur"),
    ] {
        let (s, b) = patch_avec(&c, jeton, id, corps(true)).await;
        refus(s, &b, 403, "LINE_ATTRIBUTES_CLOSED_PERIOD_ADMIN_ONLY");
        assert!(
            b["error"]["message"]
                .as_str()
                .unwrap()
                .contains("Administrateur"),
            "{nom} : {b}"
        );
    }
    let (s, b) = patch(&c, id, corps(false)).await;
    refus(s, &b, 409, "LINE_ATTRIBUTES_CLOSED_PERIOD");
    assert_eq!(
        b["error"]["details"],
        json!({ "entryCount": 1, "fiscalYears": [], "lockedThrough": "2026-03-31" }),
        "{b}"
    );
    assert!(
        b["error"]["message"]
            .as_str()
            .unwrap()
            .contains("une écriture"),
        "singulier : {b}"
    );
    let (s, b) = patch(&c, id, corps(true)).await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(
        audits(&pool, id).await[0]["closedPeriodsAcknowledged"],
        true
    );
}

/// Verrou de période (décision du mainteneur, Epic 84) : le code TVA d'une
/// ligne est figé — `400 PERIOD_LOCKED` même avec l'accusé de l'Administrateur,
/// rien d'écrit ; le libellé, lui, passe avec l'accusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_verrou_de_periode_fige_le_code_tva_meme_accuse(pool: MySqlPool) {
    let c = setup(&pool).await;
    let x = vente(&pool, &c, "V1").await;
    let (id, v, l) = vente_sans_code(&c, "2026-03-02").await;
    sqlx::query("UPDATE companies SET books_locked_through = '2026-03-31' WHERE id = ?")
        .bind(c.seeded.company_id)
        .execute(&pool)
        .await
        .unwrap();
    for ack in [false, true] {
        let (s, b) = patch(
            &c,
            id,
            json!({ "version": v, "lines": [ { "lineId": l[1], "vat": vat(x, "base", 1) } ],
                    "acknowledgeClosedPeriods": ack }),
        )
        .await;
        refus(s, &b, 400, "PERIOD_LOCKED");
        assert_eq!(
            b["error"]["details"],
            json!({ "lockedThrough": "2026-03-31", "attempted": "2026-03-02" }),
            "accusé {ack} : {b}"
        );
    }
    assert!(audits(&pool, id).await.is_empty(), "rien d'écrit");
    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "description": "Corrigé", "acknowledgeClosedPeriods": true }),
    )
    .await;
    assert_eq!(s, 200, "le libellé reste acquittable : {b}");
}

/// Exercice clos : la TVA est refusée (`400 FISCAL_YEAR_CLOSED`), le libellé
/// demande l'accusé et nomme l'exercice.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_exercice_clos(pool: MySqlPool) {
    let c = setup(&pool).await;
    let x = vente(&pool, &c, "V1").await;
    let (id, v, l) = vente_sans_code(&c, "2026-03-02").await;
    sqlx::query("UPDATE fiscal_years SET status = 'Closed' WHERE id = ?")
        .bind(c.seeded.fiscal_year_id)
        .execute(&pool)
        .await
        .unwrap();
    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [ { "lineId": l[1], "vat": vat(x, "base", 1) } ],
                "acknowledgeClosedPeriods": true }),
    )
    .await;
    refus(s, &b, 400, "FISCAL_YEAR_CLOSED");
    let (s, b) = patch(&c, id, json!({ "version": v, "description": "Corrigé" })).await;
    refus(s, &b, 409, "LINE_ATTRIBUTES_CLOSED_PERIOD");
    assert_eq!(
        b["error"]["details"]["fiscalYears"]
            .as_array()
            .unwrap()
            .len(),
        1,
        "{b}"
    );
    assert_eq!(b["error"]["details"]["lockedThrough"], Value::Null, "{b}");
}

// ---------------------------------------------------------------------------
// AC-6 — les contrôles de TVA
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_refus_par_famille(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    assujettie_2026(&pool, &c, VatMethod::Effective).await;
    let x = vente(&pool, &c, "V1").await;
    let (id, v, l) = vente_sans_code(&c, "2026-03-02").await;

    // Code d'une autre société : inconnu (rang 1).
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue 1', 'Pme', 'FR', 'FR') RETURNING id",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let etranger = code(&pool, autre, "V1", "sale", (true, false, false), "100").await;
    let (s, b) = patch(&c, id, coder(v, &l, etranger)).await;
    refus_ligne(s, &b, "VAT_CODE_NOT_FOUND", 2);

    // Code non valide pour la méthode (rang 4).
    let tdfn = code(&pool, cid, "TD", "sale", (false, true, false), "100").await;
    let (s, b) = patch(&c, id, coder(v, &l, tdfn)).await;
    refus_ligne(s, &b, "VAT_CODE_NOT_VALID_FOR_METHOD", 2);

    // Deux codes dans un groupe (rang 9).
    let y = vente(&pool, &c, "V2").await;
    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [
            { "lineId": l[1], "vat": vat(x, "base", 1) },
            { "lineId": l[2], "vat": vat(y, "tax", 1) } ] }),
    )
    .await;
    refus_ligne(s, &b, "VAT_GROUP_MIXED_CODES", 2);

    // Codée, puis la base retirée alors que la TVA reste : l'écriture entière
    // est jugée (rang 10, sur la ligne de TVA, rang 3 dans l'écriture).
    let (s, e) = patch(&c, id, coder(v, &l, x)).await;
    assert_eq!(s, 200, "{e}");
    let v = e["version"].as_i64().unwrap();
    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [ { "lineId": l[1], "vat": null } ] }),
    )
    .await;
    refus_ligne(s, &b, "VAT_TAX_LINE_WITHOUT_BASE", 3);

    // Retirer tous les codes : aucun contrôle.
    let (s, e) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [
            { "lineId": l[1], "vat": null }, { "lineId": l[2], "vat": null } ] }),
    )
    .await;
    assert_eq!(s, 200, "{e}");
    assert!(
        e["lines"]
            .as_array()
            .unwrap()
            .iter()
            .all(|l| l.get("vat").is_none())
    );
}

/// Un refus par méthode et statut : ligne de TVA en TDFN et en taux
/// forfaitaire (rang 5) ; date non assujettie (rang 3), hors inscription et
/// année non réglée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_refus_par_methode_et_statut(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(
        &pool,
        cid,
        d(2021, 1, 1),
        None,
        &[(2026, VatMethod::NetTaxRate), (2027, VatMethod::FlatRate)],
    )
    .await;
    let t = code(&pool, cid, "TT", "sale", (true, true, true), "100").await;
    for date in ["2026-03-02", "2027-03-02"] {
        let (id, v, l) = vente_sans_code(&c, date).await;
        let (s, b) = patch(&c, id, coder(v, &l, t)).await;
        refus_ligne(s, &b, "VAT_TAX_LINE_NOT_ALLOWED", 3);
    }
    for (date, motif) in [
        ("2020-06-03", "not_registered"),
        ("2025-06-03", "year_not_set"),
    ] {
        let (id, v, l) = vente_sans_code(&c, date).await;
        let (s, b) = patch(&c, id, coder(v, &l, t)).await;
        refus_ligne(s, &b, "VAT_CODE_NOT_REGISTERED", 2);
        assert_eq!(b["error"]["details"]["reason"], motif, "{b}");
    }
}

/// Un avertissement : rendu dans `warnings` (rang dans l'écriture) et écrit à
/// la racine de l'audit (`vatWarnings`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_avertissement_est_rendu_et_audite(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2026(&pool, &c, VatMethod::Effective).await;
    let x = vente(&pool, &c, "V1").await;
    let a = &c.seeded.accounts;
    let (s, e) = post(
        &c,
        json!({ "entryDate": "2026-03-02", "journal": "OD", "description": "Écart",
            "lines": [
                { "accountId": a["1100"], "debit": "108.12", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "100.00" },
                { "accountId": c.tva_due, "debit": "0", "credit": "8.12" } ] }),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    let (id, v, l) = ids(&e);
    let (s, e) = patch(&c, id, coder(v, &l, x)).await;
    assert_eq!(s, 200, "{e}");
    let w = e["warnings"].as_array().expect("warnings");
    assert_eq!(w.len(), 1, "{e}");
    assert_eq!(w[0]["code"], "VAT_AMOUNT_DEVIATION");
    assert_eq!(w[0]["line"], 3, "rang dans l'écriture : {e}");
    let audit = &audits(&pool, id).await[0];
    assert_eq!(audit["vatWarnings"], e["warnings"], "{audit}");
}

/// L'exception du rang 2 : un code devenu inactif, déjà porté par l'écriture,
/// reste admis quand on recode une autre ligne ; un code inactif neuf est
/// refusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_exception_du_rang_deux(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2026(&pool, &c, VatMethod::Effective).await;
    let x = vente(&pool, &c, "V1").await;
    let (id, v, l) = vente_sans_code(&c, "2026-03-02").await;
    let (s, e) = patch(&c, id, coder(v, &l, x)).await;
    assert_eq!(s, 200, "{e}");
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(x)
        .execute(&pool)
        .await
        .unwrap();
    // Le groupe change (1 → 2) sur les deux lignes : le code porté reste admis.
    let v = e["version"].as_i64().unwrap();
    let (s, e) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [
            { "lineId": l[1], "vat": vat(x, "base", 2) },
            { "lineId": l[2], "vat": vat(x, "tax", 2) } ] }),
    )
    .await;
    assert_eq!(s, 200, "{e}");
    let y = vente(&pool, &c, "V2").await;
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(y)
        .execute(&pool)
        .await
        .unwrap();
    let v = e["version"].as_i64().unwrap();
    let (s, b) = patch(&c, id, coder(v, &l, y)).await;
    refus_ligne(s, &b, "VAT_CODE_INACTIVE", 2);
}

/// Une requête de libellé seule ne juge pas la TVA de l'écriture (C-82-2-14) :
/// un code devenu invalide pour la méthode n'empêche pas de corriger le
/// libellé ; recoder l'écriture, si.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_libelle_seul_ne_juge_pas_la_tva(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2026(&pool, &c, VatMethod::Effective).await;
    let x = vente(&pool, &c, "V1").await;
    let (id, v, l) = vente_sans_code(&c, "2026-03-02").await;
    let (s, e) = patch(&c, id, coder(v, &l, x)).await;
    assert_eq!(s, 200, "{e}");
    sqlx::query(
        "UPDATE vat_codes SET valid_effective = FALSE, valid_net_tax_rate = TRUE WHERE id = ?",
    )
    .bind(x)
    .execute(&pool)
    .await
    .unwrap();
    let v = e["version"].as_i64().unwrap();
    let (s, e) = patch(
        &c,
        id,
        json!({ "version": v, "description": "Libellé corrigé" }),
    )
    .await;
    assert_eq!(s, 200, "{e}");
    let v = e["version"].as_i64().unwrap();
    let (s, b) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [
            { "lineId": l[1], "vat": vat(x, "base", 2) }, { "lineId": l[2], "vat": vat(x, "tax", 2) } ] }),
    )
    .await;
    refus_ligne(s, &b, "VAT_CODE_NOT_VALID_FOR_METHOD", 2);
}

/// La contre-passation se contrôle quand on la recode (rang 4) ; elle se
/// recode d'un code admis.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_contre_passation_recodee_est_controlee(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    assujettie_2026(&pool, &c, VatMethod::Effective).await;
    let x = vente(&pool, &c, "V1").await;
    let (id, _, _) = vente_sans_code(&c, "2026-03-02").await;
    let inverse = journal_entries::reverse(
        &pool,
        cid,
        id,
        Acteur::utilisateur(c.seeded.admin_user_id),
        d(2026, 3, 5),
    )
    .await
    .expect("contre-passation");
    let (rid, rv, rl) = ids(&get(&c, inverse.entry.id).await);
    let tdfn = code(&pool, cid, "TD", "sale", (false, true, false), "100").await;
    let (s, b) = patch(&c, rid, coder(rv, &rl, tdfn)).await;
    refus_ligne(s, &b, "VAT_CODE_NOT_VALID_FOR_METHOD", 2);
    let (s, e) = patch(&c, rid, coder(rv, &rl, x)).await;
    assert_eq!(s, 200, "{e}");
}

/// Une écriture scindée (part déductible à 50 %) : la ligne non déductible,
/// sans attribut, reste intacte ; recoder le groupe vers un code de même part
/// garde l'écart nul.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_ecriture_scindee_se_recode(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    assujettie_2026(&pool, &c, VatMethod::Effective).await;
    let achat = code(&pool, cid, "A50", "purchase", (true, false, false), "50").await;
    let autre = code(&pool, cid, "B50", "purchase", (true, false, false), "50").await;
    let a = &c.seeded.accounts;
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
    let (id, v, l) = ids(&e);
    let (s, e) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [
            { "lineId": l[0], "vat": vat(autre, "base", 1) },
            { "lineId": l[1], "vat": vat(autre, "tax", 1) } ] }),
    )
    .await;
    assert_eq!(s, 200, "{e}");
    assert!(e.get("warnings").is_none(), "écart nul : {e}");
    assert!(
        e["lines"][2].get("vat").is_none(),
        "non déductible intacte : {e}"
    );
    assert_eq!(e["lines"][2]["debit"], "4.0500");
}

/// Story 85-8a1 (AC-4, AC-7 f) — le geste code la ligne de base d'un produit
/// d'un code d'achat : `200`, `warnings` porte `VAT_PURCHASE_CODE_ON_REVENUE`,
/// l'audit le retient. (L'écriture d'une facture : `diminutions_codees_e2e`,
/// `sansip_jamais_herite_par_un_avoir`, nom que lui a donné la Story 85-8b.)
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s8a1_un_code_d_achat_sur_un_produit_est_signale(pool: MySqlPool) {
    let c = setup(&pool).await;
    assujettie_2026(&pool, &c, VatMethod::Effective).await;
    let achat: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective, \
         valid_net_tax_rate, valid_flat_rate, deductible_pct) \
         VALUES (?, 'AF', 'Libellé', 'purchase', NULL, TRUE, TRUE, TRUE, 100) RETURNING id",
    )
    .bind(c.seeded.company_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let a = &c.seeded.accounts;
    let (s, e) = post(
        &c,
        json!({ "entryDate": "2026-03-02", "journal": "OD", "description": "Vente",
            "lines": [
                { "accountId": a["1100"], "debit": "100.00", "credit": "0" },
                { "accountId": a["3000"], "debit": "0", "credit": "100.00" } ] }),
    )
    .await;
    assert_eq!(s, 201, "{e}");
    let (id, v, l) = ids(&e);
    let (s, e) = patch(
        &c,
        id,
        json!({ "version": v, "lines": [{ "lineId": l[1], "vat": vat(achat, "base", 1) }] }),
    )
    .await;
    assert_eq!(s, 200, "jamais un refus : {e}");
    let attendu = json!([{ "code": "VAT_PURCHASE_CODE_ON_REVENUE", "line": 2, "group": 1 }]);
    assert_eq!(e["warnings"], attendu, "{e}");
    let audit = &audits(&pool, id).await[0];
    assert_eq!(audit["vatWarnings"], attendu, "{audit}");
}
