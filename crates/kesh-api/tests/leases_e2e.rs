//! Story 80-1a (#223) — la fiche de bail à travers la frontière HTTP.
//!
//! Couvre (AC-9 à AC-11, AC-16) : les noms JSON du corps, des réponses et de
//! `details.field` ; chaque refus `LEASE_*` avec ses `details` ; ce qui se
//! contrôle au `PUT` (F14) ; les droits (Consultation, clé en lecture seule,
//! clé d'écriture auditée comme clé) ; l'anti-IDOR (404) ; le corps illisible
//! (400 `VALIDATION_ERROR`) ; les gardes du plan comptable sur le compte du
//! loyer (F18 : regroupement, devise, compte de gains ou de pertes de change)
//! et la garde symétrique ; les messages de contact de la facture, figés avant
//! l'extraction de la garde partagée. Story 80-4b : l'objet du bail, sa
//! périodicité, le régime des charges, les refus de chevauchement et de
//! changement, et le rejeu sur interblocage. Story 116-3 : les personnes du bail.
//!
//! Harnais repris de `account_currency_e2e.rs` (JWT forgé, `spawn_app` éphémère).

mod common;

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{TimeDelta, Utc};
use common::capture_rejeu::CaptureRejeu;
use common::interblocage::transaction_lourde;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::test_fixtures::{
    SeededCompany, attendre_une_requete_en_cours, seed_accounting_company,
};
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

/// Le serveur de test, l'horloge arrêtée sur `instant` s'il est donné (Story
/// 80-1c : `vatCodeIssue` se juge à la date du prochain loyer).
async fn spawn_app_a(pool: MySqlPool, instant: Option<chrono::DateTime<Utc>>) -> TestApp {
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
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
    let state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n);
    let state = match instant {
        Some(instant) => common::horloge::avec_horloge(state, instant),
        None => state,
    };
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
    pool: MySqlPool,
    app: TestApp,
    /// Jeton de l'administrateur (ou d'une clé d'API, `Bearer`).
    jwt: String,
    s: SeededCompany,
    /// Le locataire.
    contact: i64,
    /// « Produits des loyers », compte de produit imputable.
    loyers: i64,
    /// « Lac 4 », à la Rue du Lac 4.
    immeuble: i64,
    /// « Appartement 3 pièces » de cet immeuble.
    objet: i64,
}

async fn un_immeuble(pool: &MySqlPool, company_id: i64, nom: &str) -> i64 {
    sqlx::query("INSERT INTO buildings (company_id, name, address) VALUES (?, ?, 'Rue du Lac 4')")
        .bind(company_id)
        .bind(nom)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64
}

async fn un_objet_de(pool: &MySqlPool, immeuble: i64, libelle: &str) -> i64 {
    sqlx::query("INSERT INTO building_units (building_id, label) VALUES (?, ?)")
        .bind(immeuble)
        .bind(libelle)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64
}

/// Un objet neuf de l'immeuble du montage.
async fn un_objet(ctx: &Ctx, libelle: &str) -> i64 {
    un_objet_de(&ctx.pool, ctx.immeuble, libelle).await
}

async fn compte(pool: &MySqlPool, company_id: i64, numero: &str, type_: &str) -> i64 {
    sqlx::query("INSERT INTO accounts (company_id, number, name, account_type) VALUES (?, ?, ?, ?)")
        .bind(company_id)
        .bind(numero)
        .bind(format!("Compte {numero}"))
        .bind(type_)
        .execute(pool)
        .await
        .unwrap()
        .last_insert_id() as i64
}

async fn contact(pool: &MySqlPool, company_id: i64, nom: &str) -> i64 {
    sqlx::query(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Personne', ?, FALSE, FALSE)",
    )
    .bind(company_id)
    .bind(nom)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

async fn monter(pool: &MySqlPool) -> Ctx {
    monter_a(pool, None).await
}

/// [`monter`], l'horloge du serveur arrêtée sur `instant` s'il est donné.
async fn monter_a(pool: &MySqlPool, instant: Option<chrono::DateTime<Utc>>) -> Ctx {
    let s = seed_accounting_company(pool).await.unwrap();
    let app = spawn_app_a(pool.clone(), instant).await;
    let jwt = forge_jwt(s.admin_user_id, "Admin", s.company_id);
    let contact = contact(pool, s.company_id, "Jean Exemple").await;
    let loyers = compte(pool, s.company_id, "3400", "Revenue").await;
    let immeuble = un_immeuble(pool, s.company_id, "Lac 4").await;
    let objet = un_objet_de(pool, immeuble, "Appartement 3 pièces").await;
    Ctx {
        pool: pool.clone(),
        app,
        jwt,
        s,
        contact,
        loyers,
        immeuble,
        objet,
    }
}

/// Une seconde société, avec son administrateur et un compte de produit (le
/// montage `seed_accounting_company` ne se joue qu'une fois par base : son
/// administrateur porte un nom fixe).
struct Autre {
    company_id: i64,
    admin_user_id: i64,
    produit: i64,
}

async fn autre_societe(pool: &MySqlPool) -> Autre {
    let company_id = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue Autre 1, 1000 Lausanne', 'Pme', 'FR', 'FR')",
    )
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let admin_user_id = sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) \
         VALUES ('admin-autre', ?, 'Admin', TRUE, ?)",
    )
    .bind(kesh_db::test_fixtures::ADMIN_PASSWORD_HASH)
    .bind(company_id)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let produit = compte(pool, company_id, "3000", "Revenue").await;
    Autre {
        company_id,
        admin_user_id,
        produit,
    }
}

async fn envoyer_avec(
    ctx: &Ctx,
    jeton: &str,
    methode: reqwest::Method,
    chemin: &str,
    corps: Option<Value>,
) -> (u16, Value) {
    let mut req = ctx
        .app
        .client
        .request(methode, format!("{}{chemin}", ctx.app.base_url))
        .bearer_auth(jeton);
    if let Some(c) = corps {
        req = req.json(&c);
    }
    let resp = req.send().await.unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

async fn envoyer(
    ctx: &Ctx,
    methode: reqwest::Method,
    chemin: &str,
    corps: Option<Value>,
) -> (u16, Value) {
    envoyer_avec(ctx, &ctx.jwt, methode, chemin, corps).await
}

fn code(corps: &Value) -> &str {
    corps["error"]["code"].as_str().unwrap_or("")
}

/// Un corps de création valide : entrée le 1er avril 2020, deux lignes.
fn corps(ctx: &Ctx) -> Value {
    json!({
        "contactId": ctx.contact,
        "unitId": ctx.objet,
        "startDate": "2020-04-01",
        "fixedTerm": false,
        "endDate": null,
        "dueTerms": "payable d'avance le 1er du mois",
        "noticeMonths": 3,
        "terminationTerms": "pour la fin d'un mois, sauf décembre",
        "referenceRate": "1.75",
        "cpiAtSignature": "101.2",
        "lastAdjustmentDate": "2021-04-01",
        "depositHeld": true,
        "depositAmount": "4500.00",
        "depositBank": "Banque cantonale",
        "depositDate": "2020-03-15",
        "remark": "Clés remises le 31 mars",
        "rentAccountId": ctx.loyers,
        "amounts": [
            { "validFrom": "2021-04-01", "rentAmount": "1550.00" },
            { "validFrom": "2020-04-01", "rentAmount": "1500.00" }
        ],
    })
}

async fn creer(ctx: &Ctx, c: Value) -> (u16, Value) {
    envoyer(ctx, reqwest::Method::POST, "/api/v1/leases", Some(c)).await
}

async fn creer_ok(ctx: &Ctx) -> Value {
    let (st, b) = creer(ctx, corps(ctx)).await;
    assert_eq!(st, 201, "{b}");
    b
}

/// Le corps d'un `PUT` qui reprend la fiche `fiche` telle qu'elle est.
fn corps_put(ctx: &Ctx, fiche: &Value) -> Value {
    let mut c = corps(ctx);
    c["unitId"] = fiche["unit"]["id"].clone();
    c["version"] = fiche["version"].clone();
    c["parties"] = parties_de(fiche);
    c["familyHome"] = fiche["familyHome"].clone();
    c["jointLiability"] = fiche["jointLiability"].clone();
    c
}

/// Les personnes d'une fiche lue, telles que le `PUT` les attend.
fn parties_de(fiche: &Value) -> Value {
    fiche["parties"]
        .as_array()
        .expect("parties")
        .iter()
        .map(|p| json!({ "contactId": p["contactId"], "role": p["role"] }))
        .collect()
}

async fn modifier(ctx: &Ctx, id: i64, c: Value) -> (u16, Value) {
    envoyer(
        ctx,
        reqwest::Method::PUT,
        &format!("/api/v1/leases/{id}"),
        Some(c),
    )
    .await
}

async fn geste(ctx: &Ctx, id: i64, quoi: &str, version: &Value) -> (u16, Value) {
    envoyer(
        ctx,
        reqwest::Method::PUT,
        &format!("/api/v1/leases/{id}/{quoi}"),
        Some(json!({ "version": version })),
    )
    .await
}

async fn nombre_de_baux(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM leases")
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Les clés d'un objet JSON, triées.
fn cles(v: &Value) -> Vec<String> {
    let mut k: Vec<String> = v.as_object().unwrap().keys().cloned().collect();
    k.sort();
    k
}

// ============================================================
// Lecture, noms JSON
// ============================================================

/// AC-9 — les noms JSON de la réponse sont figés, l'historique est trié par
/// date, les montants voyagent en chaînes ; `state` et `currentRent` au détail.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn creation_rend_la_fiche_entiere_aux_noms_figes(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let b = creer_ok(&ctx).await;
    let mut attendus: Vec<String> = [
        "id",
        "contact",
        "unit",
        "building",
        "billingMonths",
        "billingAnchorMonth",
        "standingOrder",
        "startDate",
        "fixedTerm",
        "endDate",
        "dueTerms",
        "noticeMonths",
        "terminationTerms",
        "referenceRate",
        "cpiAtSignature",
        "lastAdjustmentDate",
        "depositHeld",
        "depositAmount",
        "depositBank",
        "depositDate",
        "remark",
        "rentAccountId",
        "vatCodeId",
        "vatCodeIssue",
        "amounts",
        "parties",
        "familyHome",
        "jointLiability",
        "state",
        "currentRent",
        "currentChargesRegime",
        "active",
        "version",
        "createdAt",
        "updatedAt",
    ]
    .iter()
    .map(|s| s.to_string())
    .collect();
    attendus.sort();
    assert_eq!(cles(&b), attendus);
    assert_eq!(
        b["contact"],
        json!({ "id": ctx.contact, "name": "Jean Exemple" })
    );
    assert_eq!(
        b["amounts"],
        json!([
            { "validFrom": "2020-04-01", "rentAmount": "1500.00",
              "chargesRegime": "included", "chargesAmount": null },
            { "validFrom": "2021-04-01", "rentAmount": "1550.00",
              "chargesRegime": "included", "chargesAmount": null }
        ])
    );
    assert_eq!(
        b["unit"],
        json!({ "id": ctx.objet, "label": "Appartement 3 pièces" })
    );
    assert_eq!(
        b["building"],
        json!({ "id": ctx.immeuble, "name": "Lac 4", "address": "Rue du Lac 4" })
    );
    assert_eq!(
        (
            &b["billingMonths"],
            &b["billingAnchorMonth"],
            &b["standingOrder"],
            &b["currentChargesRegime"]
        ),
        (&json!(1), &json!(1), &json!(false), &json!("included")),
        "valeurs par défaut"
    );
    assert_eq!(b["depositAmount"], "4500.00");
    assert_eq!(b["referenceRate"], "1.75");
    assert_eq!(b["noticeMonths"], 3);
    assert_eq!(b["dueTerms"], "payable d'avance le 1er du mois");
    assert_eq!(b["state"], "current");
    assert_eq!(b["currentRent"], "1550.00");
    assert_eq!(b["version"], 1);

    let id = b["id"].as_i64().unwrap();
    let (st, detail) = envoyer(
        &ctx,
        reqwest::Method::GET,
        &format!("/api/v1/leases/{id}"),
        None,
    )
    .await;
    assert_eq!(st, 200, "{detail}");
    assert_eq!(detail, b, "le détail égale la réponse de la création");
}

/// Les décimales se jugent sur la valeur : un loyer `"1500.000"`, un taux
/// `"1.250"` et une garantie `"4500.000"` sont acceptés (`201`) et relus
/// normalisés à deux décimales, au `POST` comme au `PUT`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn decimales_a_zeros_non_significatifs_acceptees_et_normalisees(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let mut c = corps(&ctx);
    c["referenceRate"] = json!("1.250");
    c["depositAmount"] = json!("4500.000");
    c["amounts"] = json!([{ "validFrom": "2020-04-01", "rentAmount": "1500.000" }]);
    let (st, b) = creer(&ctx, c).await;
    assert_eq!(st, 201, "{b}");
    assert_eq!(b["amounts"][0]["rentAmount"], "1500.00");
    assert_eq!(b["referenceRate"], "1.25");
    assert_eq!(b["depositAmount"], "4500.00");

    let id = b["id"].as_i64().unwrap();
    let mut put = corps_put(&ctx, &b);
    put["depositAmount"] = json!("0.000");
    put["referenceRate"] = json!("1.250");
    put["amounts"] = json!([{ "validFrom": "2020-04-01", "rentAmount": "1600.500" }]);
    let (st, b2) = modifier(&ctx, id, put).await;
    assert_eq!(st, 200, "{b2}");
    assert_eq!(b2["amounts"][0]["rentAmount"], "1600.50");
    assert_eq!(b2["depositAmount"], "0.00");
    assert_eq!(b2["referenceRate"], "1.25");
}

/// AC-9, F7, F12 — l'élément de liste porte `rentAccountId`, `createdAt`, et
/// le loyer en vigueur d'un bail terminé est sa dernière ligne ; un bail à
/// venir n'a pas de loyer en vigueur ; les archivées n'apparaissent qu'avec
/// `includeArchived=true`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn liste_porte_compte_creation_etat_et_loyer_en_vigueur(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let mut termine = corps(&ctx);
    termine["unitId"] = json!(un_objet(&ctx, "Place de parc n° 4").await);
    termine["fixedTerm"] = json!(true);
    termine["endDate"] = json!("2021-12-31");
    let (st, t) = creer(&ctx, termine).await;
    assert_eq!(st, 201, "{t}");
    let mut avenir = corps(&ctx);
    avenir["unitId"] = json!(un_objet(&ctx, "Cave").await);
    avenir["startDate"] = json!("2099-01-01");
    avenir["amounts"] = json!([{ "validFrom": "2099-01-01", "rentAmount": "80.00" }]);
    let (st, a) = creer(&ctx, avenir).await;
    assert_eq!(st, 201, "{a}");
    let (st, _) = geste(&ctx, a["id"].as_i64().unwrap(), "archive", &a["version"]).await;
    assert_eq!(st, 200);

    let (st, l) = envoyer(&ctx, reqwest::Method::GET, "/api/v1/leases", None).await;
    assert_eq!(st, 200, "{l}");
    assert_eq!(l["total"], 1, "l'archivée est cachée par défaut");
    let item = &l["items"][0];
    let mut attendus = vec![
        "id",
        "contact",
        "unit",
        "building",
        "billingMonths",
        "billingAnchorMonth",
        "standingOrder",
        "startDate",
        "endDate",
        "state",
        "currentRent",
        "currentChargesRegime",
        "rentAccountId",
        "vatCodeId",
        "vatCodeIssue",
        "createdAt",
        "active",
        "version",
    ];
    attendus.sort();
    assert_eq!(cles(item), attendus);
    assert_eq!(item["vatCodeId"], Value::Null, "bail sans code");
    assert_eq!(item["state"], "ended");
    assert_eq!(
        item["currentRent"], "1550.00",
        "bail terminé : la dernière ligne"
    );
    assert_eq!(item["rentAccountId"], ctx.loyers);
    assert!(item["createdAt"].is_string());

    let (st, l) = envoyer(
        &ctx,
        reqwest::Method::GET,
        "/api/v1/leases?includeArchived=true&limit=100",
        None,
    )
    .await;
    assert_eq!(st, 200, "{l}");
    assert_eq!(l["total"], 2);
    let archive = l["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["unit"]["label"] == "Cave")
        .unwrap();
    assert_eq!(archive["state"], "archived");
    assert_eq!(
        archive["currentRent"],
        Value::Null,
        "avant l'entrée : aucun loyer"
    );

    // Recherche sur le nom du locataire, l'immeuble, puis l'objet (LIKE, motif échappé).
    for (q, n) in [
        ("Exemple", 1),
        ("Lac", 1),
        ("parc", 1),
        ("100%", 0),
        ("Inconnu", 0),
    ] {
        let (st, l) = envoyer(
            &ctx,
            reqwest::Method::GET,
            &format!("/api/v1/leases?search={}", urlencoding(q)),
            None,
        )
        .await;
        assert_eq!(st, 200, "{l}");
        assert_eq!(l["total"], n, "recherche « {q} »");
    }
    let long = "a".repeat(101);
    let (st, l) = envoyer(
        &ctx,
        reqwest::Method::GET,
        &format!("/api/v1/leases?search={long}"),
        None,
    )
    .await;
    assert_eq!((st, code(&l)), (400, "VALIDATION_ERROR"));
}

fn urlencoding(s: &str) -> String {
    s.replace('%', "%25").replace(' ', "%20")
}

// ============================================================
// Refus de kesh-core, avec details
// ============================================================

/// AC-9, AC-16 — un refus par règle de `kesh-core`, son code et ses `details`
/// (noms JSON des champs, `rentIndex` dans la liste envoyée) ; rien n'est créé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn chaque_regle_rend_son_code_et_son_champ(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    type Muter = fn(&mut Value);
    let cas: Vec<(Muter, &str, Value)> = vec![
        (
            |c| c["billingMonths"] = json!(2),
            "LEASE_FIELD_INVALID",
            json!({ "field": "billingMonths" }),
        ),
        (
            |c| c["billingAnchorMonth"] = json!(13),
            "LEASE_FIELD_INVALID",
            json!({ "field": "billingAnchorMonth" }),
        ),
        (
            |c| {
                c["amounts"][1]["chargesRegime"] = json!("flat");
                c["amounts"][1]["chargesAmount"] = json!("150.00");
            },
            "LEASE_CHARGES_REGIME_NOT_AVAILABLE",
            json!({ "field": "chargesRegime", "rentIndex": 1, "regime": "flat" }),
        ),
        (
            |c| c["amounts"][0]["chargesRegime"] = json!("advance"),
            "LEASE_CHARGES_REGIME_NOT_AVAILABLE",
            json!({ "field": "chargesRegime", "rentIndex": 0, "regime": "advance" }),
        ),
        (
            |c| c["amounts"][1]["chargesRegime"] = json!("Included"),
            "LEASE_FIELD_INVALID",
            json!({ "field": "chargesRegime", "rentIndex": 1 }),
        ),
        (
            |c| {
                c["amounts"][1]["chargesRegime"] = json!("statement");
                c["amounts"][1]["chargesAmount"] = json!("150.00");
            },
            "LEASE_FIELD_INVALID",
            json!({ "field": "chargesAmount", "rentIndex": 1 }),
        ),
        (
            |c| c["dueTerms"] = json!("x".repeat(256)),
            "LEASE_FIELD_INVALID",
            json!({ "field": "dueTerms" }),
        ),
        (
            |c| c["noticeMonths"] = json!(25),
            "LEASE_FIELD_INVALID",
            json!({ "field": "noticeMonths" }),
        ),
        (
            |c| c["referenceRate"] = json!("20.01"),
            "LEASE_FIELD_INVALID",
            json!({ "field": "referenceRate" }),
        ),
        (
            |c| c["depositAmount"] = json!("-1.00"),
            "LEASE_FIELD_INVALID",
            json!({ "field": "depositAmount" }),
        ),
        (
            |c| c["endDate"] = json!("2020-03-31"),
            "LEASE_END_BEFORE_START",
            json!({ "field": "endDate" }),
        ),
        (
            |c| c["fixedTerm"] = json!(true),
            "LEASE_FIXED_TERM_WITHOUT_END",
            json!({ "field": "endDate" }),
        ),
        (
            |c| c["amounts"] = json!([]),
            "LEASE_RENTS_EMPTY",
            json!({ "field": "amounts" }),
        ),
        (
            |c| {
                c["amounts"] = json!(
                    (0..121)
                        .map(|i| json!({
                            "validFrom": (chrono::NaiveDate::from_ymd_opt(2020, 4, 1).unwrap()
                                + chrono::Days::new(i)).to_string(),
                            "rentAmount": "100.00"
                        }))
                        .collect::<Vec<_>>()
                )
            },
            "LEASE_RENTS_TOO_MANY",
            json!({ "field": "amounts" }),
        ),
        (
            |c| c["amounts"][1]["validFrom"] = json!("2020-05-01"),
            "LEASE_FIRST_RENT_NOT_AT_START",
            json!({ "field": "validFrom", "rentIndex": 1, "validFrom": "2020-05-01" }),
        ),
        (
            |c| c["amounts"][0]["validFrom"] = json!("2020-04-01"),
            "LEASE_RENT_DATE_DUPLICATE",
            json!({ "field": "validFrom", "rentIndex": 1, "validFrom": "2020-04-01" }),
        ),
        (
            |c| c["endDate"] = json!("2021-03-31"),
            "LEASE_RENT_AFTER_END",
            json!({ "field": "validFrom", "rentIndex": 0, "validFrom": "2021-04-01" }),
        ),
        (
            |c| c["amounts"][0]["rentAmount"] = json!("0.00"),
            "LEASE_AMOUNT_INVALID",
            json!({ "field": "rentAmount", "rentIndex": 0, "validFrom": "2021-04-01" }),
        ),
        (
            |c| c["amounts"][0]["rentAmount"] = json!("1550.005"),
            "LEASE_AMOUNT_INVALID",
            json!({ "field": "rentAmount", "rentIndex": 0, "validFrom": "2021-04-01" }),
        ),
        (
            |c| c["depositHeld"] = json!(false),
            "LEASE_DEPOSIT_INCONSISTENT",
            json!({ "field": "depositHeld" }),
        ),
    ];
    for (muter, attendu, details) in cas {
        let mut c = corps(&ctx);
        muter(&mut c);
        let (st, b) = creer(&ctx, c).await;
        assert_eq!((st, code(&b)), (400, attendu), "{b}");
        assert_eq!(b["error"]["details"], details, "{attendu}");
        assert!(
            b["error"]["message"]
                .as_str()
                .is_some_and(|m| !m.is_empty()),
            "{b}"
        );
    }
    assert_eq!(nombre_de_baux(&pool).await, 0, "rien n'est créé");
}

/// AC-9 (B2-P3, L6) — un montant illisible rend 400 `VALIDATION_ERROR` (et non
/// le 422 natif d'Axum), sans créer de fiche ; de même un `contactId` ou
/// un `unitId` absent au `POST`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn corps_illisible_rend_400_validation_error(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    for champ in ["rentAmount", "depositAmount", "referenceRate"] {
        let mut c = corps(&ctx);
        if champ == "rentAmount" {
            c["amounts"][0]["rentAmount"] = json!("abc");
        } else {
            c[champ] = json!("abc");
        }
        let (st, b) = creer(&ctx, c).await;
        assert_eq!((st, code(&b)), (400, "VALIDATION_ERROR"), "{champ} : {b}");
    }
    for champ in ["contactId", "unitId"] {
        let mut c = corps(&ctx);
        c.as_object_mut().unwrap().remove(champ);
        let (st, b) = creer(&ctx, c).await;
        assert_eq!((st, code(&b)), (400, "VALIDATION_ERROR"), "{champ} : {b}");
    }
    assert_eq!(nombre_de_baux(&pool).await, 0);
}

// ============================================================
// Locataire, TVA, compte du loyer
// ============================================================

/// AC-9 — locataire introuvable, d'une autre société (indiscernables), archivé ;
/// un contact qui n'est pas client est accepté (F1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn locataire_controle_a_la_creation(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let autre = autre_societe(&pool).await;
    let etranger = contact(&pool, autre.company_id, "Hors société").await;
    let archive = contact(&pool, ctx.s.company_id, "Ancien").await;
    sqlx::query("UPDATE contacts SET active = FALSE WHERE id = ?")
        .bind(archive)
        .execute(&pool)
        .await
        .unwrap();
    for (id, attendu) in [
        (i64::MAX, "LEASE_TENANT_INVALID"),
        (etranger, "LEASE_TENANT_INVALID"),
        (archive, "LEASE_TENANT_ARCHIVED"),
    ] {
        let mut c = corps(&ctx);
        c["contactId"] = json!(id);
        let (st, b) = creer(&ctx, c).await;
        assert_eq!((st, code(&b)), (400, attendu), "{b}");
        assert_eq!(b["error"]["details"], json!({ "field": "contactId" }));
    }
    assert_eq!(nombre_de_baux(&pool).await, 0);
    creer_ok(&ctx).await;
}

/// Pose le multi-devises par SQL : `(gain, perte, conversion)`.
async fn multi(pool: &MySqlPool, ctx: &Ctx) -> (i64, i64, i64) {
    let c = ctx.s.company_id;
    let gain = compte(pool, c, "6950", "Revenue").await;
    let perte = compte(pool, c, "6960", "Expense").await;
    let transit = compte(pool, c, "1090", "Asset").await;
    sqlx::query(
        "UPDATE companies SET multi_currency_enabled = TRUE, fx_gain_account_id = ?, \
         fx_loss_account_id = ?, fx_transit_account_id = ? WHERE id = ?",
    )
    .bind(gain)
    .bind(perte)
    .bind(transit)
    .bind(c)
    .execute(pool)
    .await
    .unwrap();
    (gain, perte, transit)
}

/// AC-9, F5 — les six raisons du refus du compte du loyer, au `POST`, sur le
/// champ `rentAccountId` ; le compte de change propre nomme son titulaire.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_du_loyer_six_raisons(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let c = ctx.s.company_id;
    let autre = autre_societe(&pool).await;
    let archive = compte(&pool, c, "3410", "Revenue").await;
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(archive)
        .execute(&pool)
        .await
        .unwrap();
    let charge = compte(&pool, c, "6000", "Expense").await;
    let titre = compte(&pool, c, "3420", "Revenue").await;
    sqlx::query("UPDATE accounts SET postable = FALSE WHERE id = ?")
        .bind(titre)
        .execute(&pool)
        .await
        .unwrap();
    let (gain, _, _) = multi(&pool, &ctx).await;
    let en_devise = compte(&pool, c, "3430", "Revenue").await;
    sqlx::query("UPDATE accounts SET currency = 'EUR' WHERE id = ?")
        .bind(en_devise)
        .execute(&pool)
        .await
        .unwrap();
    // Un compte de pertes propre à un compte en devise : une charge, mais la
    // désignation propre suffit au refus.
    let perte_propre = compte(&pool, c, "3440", "Revenue").await;
    let titulaire = compte(&pool, c, "1025", "Asset").await;
    sqlx::query("UPDATE accounts SET currency = 'USD', fx_gain_account_id = ?, fx_loss_account_id = ? WHERE id = ?")
        .bind(gain)
        .bind(perte_propre)
        .bind(titulaire)
        .execute(&pool)
        .await
        .unwrap();

    let cas = [
        (
            i64::MAX,
            json!({ "field": "rentAccountId", "reason": "UNKNOWN_OR_CROSS_COMPANY" }),
        ),
        (
            autre.produit,
            json!({ "field": "rentAccountId", "reason": "UNKNOWN_OR_CROSS_COMPANY" }),
        ),
        (
            archive,
            json!({ "field": "rentAccountId", "reason": "INACTIVE" }),
        ),
        (
            charge,
            json!({ "field": "rentAccountId", "reason": "NOT_REVENUE" }),
        ),
        (
            titre,
            json!({ "field": "rentAccountId", "reason": "NOT_POSTABLE" }),
        ),
        (
            en_devise,
            json!({ "field": "rentAccountId", "reason": "FOREIGN_CURRENCY" }),
        ),
        (
            gain,
            json!({ "field": "rentAccountId", "reason": "FX_DIFFERENCE_ACCOUNT", "designation": "gain" }),
        ),
        (
            perte_propre,
            json!({ "field": "rentAccountId", "reason": "FX_DIFFERENCE_ACCOUNT", "designation": "loss",
                    "holderAccountId": titulaire, "holderNumber": "1025" }),
        ),
    ];
    for (compte_loyer, details) in cas {
        let mut corps_ = corps(&ctx);
        corps_["rentAccountId"] = json!(compte_loyer);
        let (st, b) = creer(&ctx, corps_).await;
        assert_eq!((st, code(&b)), (400, "LEASE_ACCOUNT_INVALID"), "{b}");
        assert_eq!(b["error"]["details"], details);
    }
    let mut corps_ = corps(&ctx);
    corps_["rentAccountId"] = json!(perte_propre);
    let (_, b) = creer(&ctx, corps_).await;
    assert!(
        b["error"]["message"].as_str().unwrap().contains("1025"),
        "le compte propre nomme son titulaire : {b}"
    );
    assert_eq!(nombre_de_baux(&pool).await, 0);
}

/// F14, AC-16 — le contact puis le compte du loyer archivés après la création :
/// un `PUT` qui n'y touche pas réussit ; un `PUT` qui remplace le compte par un
/// compte archivé est refusé ; la garde symétrique au `PUT` qui change le
/// compte (compte de gains de change) ; inchangé, il n'est pas recontrôlé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn put_ne_recontrole_que_ce_qui_change(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    sqlx::query("UPDATE contacts SET active = FALSE WHERE id = ?")
        .bind(ctx.contact)
        .execute(&pool)
        .await
        .unwrap();
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(ctx.loyers)
        .execute(&pool)
        .await
        .unwrap();
    // Le locataire part : fin posée, une ligne corrigée.
    let mut c = corps_put(&ctx, &b);
    c["endDate"] = json!("2026-03-31");
    c["amounts"][0]["rentAmount"] = json!("1560.00");
    let (st, apres) = modifier(&ctx, id, c).await;
    assert_eq!(st, 200, "{apres}");
    assert_eq!(apres["version"], 2);

    // Le compte remplacé par un autre compte archivé : refusé.
    let archive2 = compte(&pool, ctx.s.company_id, "3450", "Revenue").await;
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(archive2)
        .execute(&pool)
        .await
        .unwrap();
    let mut c = corps_put(&ctx, &apres);
    c["endDate"] = json!("2026-03-31");
    c["rentAccountId"] = json!(archive2);
    let (st, e) = modifier(&ctx, id, c).await;
    assert_eq!((st, code(&e)), (400, "LEASE_ACCOUNT_INVALID"), "{e}");
    assert_eq!(e["error"]["details"]["reason"], "INACTIVE");

    // Garde symétrique : un compte de gains de change ne devient pas compte du loyer.
    let (gain, _, _) = multi(&pool, &ctx).await;
    let mut c = corps_put(&ctx, &apres);
    c["endDate"] = json!("2026-03-31");
    c["rentAccountId"] = json!(gain);
    let (st, e) = modifier(&ctx, id, c).await;
    assert_eq!((st, code(&e)), (400, "LEASE_ACCOUNT_INVALID"), "{e}");
    assert_eq!(e["error"]["details"]["reason"], "FX_DIFFERENCE_ACCOUNT");
    assert_eq!(e["error"]["details"]["designation"], "gain");

    // Un code TVA changé vers un inconnu : refusé (Story 80-1c).
    let mut c = corps_put(&ctx, &apres);
    c["endDate"] = json!("2026-03-31");
    c["vatCodeId"] = json!(987_654_321_i64);
    let (st, e) = modifier(&ctx, id, c).await;
    assert_eq!((st, code(&e)), (400, "VAT_CODE_NOT_FOUND"), "{e}");
}

/// F14 — le compte du loyer **inchangé**, devenu compte de change depuis, ne
/// bloque pas la modification d'un autre champ.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_inchange_devenu_compte_de_change_n_est_pas_recontrole(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    sqlx::query(
        "UPDATE companies SET multi_currency_enabled = TRUE, fx_gain_account_id = ? WHERE id = ?",
    )
    .bind(ctx.loyers)
    .bind(ctx.s.company_id)
    .execute(&pool)
    .await
    .unwrap();
    let mut c = corps_put(&ctx, &b);
    c["remark"] = json!("Remarque changée");
    let (st, apres) = modifier(&ctx, id, c).await;
    assert_eq!(st, 200, "{apres}");
    assert_eq!(apres["remark"], "Remarque changée");
}

// ============================================================
// PUT, archivage, réactivation
// ============================================================

/// AC-9 — version périmée (même corps identique), fiche archivée, archivage
/// d'une archivée, réactivation d'une active, no-op, `contactId` et `unitId`
/// absents.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn put_archive_reactive_et_leurs_refus(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();

    // No-op : corps identique, lignes permutées → version inchangée.
    let (st, same) = modifier(&ctx, id, corps_put(&ctx, &b)).await;
    assert_eq!(st, 200, "{same}");
    assert_eq!(same["version"], 1, "aucun changement : version inchangée");

    // contactId et unitId absents : le locataire et l'objet restent.
    let mut c = corps_put(&ctx, &b);
    c.as_object_mut().unwrap().remove("contactId");
    c.as_object_mut().unwrap().remove("unitId");
    c["remark"] = json!("modifiée");
    let (st, v2) = modifier(&ctx, id, c).await;
    assert_eq!(st, 200, "{v2}");
    assert_eq!(v2["version"], 2);

    // Version périmée, même avec un corps identique à la base.
    let mut c = corps_put(&ctx, &v2);
    c["remark"] = json!("modifiée");
    c["version"] = json!(1);
    let (st, e) = modifier(&ctx, id, c).await;
    assert_eq!(st, 409, "{e}");
    assert_eq!(code(&e), "OPTIMISTIC_LOCK_CONFLICT");

    // Réactiver une fiche active.
    let (st, e) = geste(&ctx, id, "reactivate", &v2["version"]).await;
    assert_eq!((st, code(&e)), (409, "LEASE_NOT_ARCHIVED"), "{e}");
    // Archiver, puis de nouveau.
    let (st, arch) = geste(&ctx, id, "archive", &v2["version"]).await;
    assert_eq!(st, 200, "{arch}");
    assert_eq!(arch["active"], false);
    assert_eq!(arch["state"], "archived");
    let (st, e) = geste(&ctx, id, "archive", &arch["version"]).await;
    assert_eq!((st, code(&e)), (409, "LEASE_ARCHIVED"), "{e}");
    // Une fiche archivée ne se modifie pas.
    let mut c = corps_put(&ctx, &arch);
    c["remark"] = json!("encore");
    let (st, e) = modifier(&ctx, id, c).await;
    assert_eq!((st, code(&e)), (409, "LEASE_ARCHIVED"), "{e}");
    // Réactiver : sans recontrôle du locataire archivé entre-temps.
    sqlx::query("UPDATE contacts SET active = FALSE WHERE id = ?")
        .bind(ctx.contact)
        .execute(&pool)
        .await
        .unwrap();
    let (st, re) = geste(&ctx, id, "reactivate", &arch["version"]).await;
    assert_eq!(st, 200, "{re}");
    assert_eq!(re["active"], true);
    assert_eq!(re["version"], 4);

    // Les quatre actions au journal, dans l'ordre.
    let actions: Vec<String> = sqlx::query_scalar(
        "SELECT action FROM audit_log WHERE entity_type = 'lease' AND entity_id = ? ORDER BY id",
    )
    .bind(id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(
        actions,
        [
            "lease.created",
            "lease.updated",
            "lease.archived",
            "lease.reactivated"
        ]
    );
}

/// Anti-IDOR — la fiche d'une autre société est introuvable (404) sur toutes
/// les routes, jamais 403.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fiche_d_une_autre_societe_est_introuvable(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    let autre = autre_societe(&pool).await;
    let jeton = forge_jwt(autre.admin_user_id, "Admin", autre.company_id);
    let (st, _) = envoyer_avec(
        &ctx,
        &jeton,
        reqwest::Method::GET,
        &format!("/api/v1/leases/{id}"),
        None,
    )
    .await;
    assert_eq!(st, 404);
    let (st, _) = envoyer_avec(
        &ctx,
        &jeton,
        reqwest::Method::PUT,
        &format!("/api/v1/leases/{id}"),
        Some(corps_put(&ctx, &b)),
    )
    .await;
    assert_eq!(st, 404);
    for quoi in ["archive", "reactivate"] {
        let (st, _) = envoyer_avec(
            &ctx,
            &jeton,
            reqwest::Method::PUT,
            &format!("/api/v1/leases/{id}/{quoi}"),
            Some(json!({ "version": 1 })),
        )
        .await;
        assert_eq!(st, 404, "{quoi}");
    }
    let (st, l) = envoyer_avec(&ctx, &jeton, reqwest::Method::GET, "/api/v1/leases", None).await;
    assert_eq!(st, 200);
    assert_eq!(l["total"], 0);
}

// ============================================================
// Droits et acteur d'audit
// ============================================================

/// F13 — Consultation lit mais n'écrit pas (403) ; une clé en lecture seule
/// reçoit 403 `API_KEY_READ_ONLY` ; une clé d'écriture crée, modifie, archive
/// et réactive, chaque entrée d'audit portant la clé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn droits_et_cle_d_api(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let lecteur = kesh_db::repositories::users::create(
        &pool,
        kesh_db::entities::NewUser {
            username: "lecteur".into(),
            password_hash: kesh_db::test_fixtures::ADMIN_PASSWORD_HASH.into(),
            role: kesh_db::entities::Role::Consultation,
            active: true,
            company_id: ctx.s.company_id,
            email: None,
        },
    )
    .await
    .unwrap();
    let jeton_lecteur = forge_jwt(lecteur.id, "Consultation", ctx.s.company_id);
    let (st, _) = envoyer_avec(
        &ctx,
        &jeton_lecteur,
        reqwest::Method::POST,
        "/api/v1/leases",
        Some(corps(&ctx)),
    )
    .await;
    assert_eq!(st, 403);
    let (st, _) = envoyer_avec(
        &ctx,
        &jeton_lecteur,
        reqwest::Method::GET,
        "/api/v1/leases",
        None,
    )
    .await;
    assert_eq!(st, 200, "Consultation lit");

    let (_, cle_lecture) = common::audit_traces::create_key_via_http(
        &ctx.app.client,
        &ctx.app.base_url,
        &ctx.jwt,
        "lecture",
        "read",
    )
    .await;
    let (st, e) = envoyer_avec(
        &ctx,
        &cle_lecture,
        reqwest::Method::POST,
        "/api/v1/leases",
        Some(corps(&ctx)),
    )
    .await;
    assert_eq!((st, code(&e)), (403, "API_KEY_READ_ONLY"), "{e}");

    let (cle_id, cle) = common::audit_traces::create_key_via_http(
        &ctx.app.client,
        &ctx.app.base_url,
        &ctx.jwt,
        "ecriture",
        "read-write",
    )
    .await;
    let (st, b) = envoyer_avec(
        &ctx,
        &cle,
        reqwest::Method::POST,
        "/api/v1/leases",
        Some(corps(&ctx)),
    )
    .await;
    assert_eq!(st, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let mut c = corps_put(&ctx, &b);
    c["remark"] = json!("par la clé");
    let (st, b) = envoyer_avec(
        &ctx,
        &cle,
        reqwest::Method::PUT,
        &format!("/api/v1/leases/{id}"),
        Some(c),
    )
    .await;
    assert_eq!(st, 200, "{b}");
    let (st, b) = envoyer_avec(
        &ctx,
        &cle,
        reqwest::Method::PUT,
        &format!("/api/v1/leases/{id}/archive"),
        Some(json!({ "version": b["version"] })),
    )
    .await;
    assert_eq!(st, 200, "{b}");
    let (st, b) = envoyer_avec(
        &ctx,
        &cle,
        reqwest::Method::PUT,
        &format!("/api/v1/leases/{id}/reactivate"),
        Some(json!({ "version": b["version"] })),
    )
    .await;
    assert_eq!(st, 200, "{b}");
    let lignes: Vec<(String, String, Option<i64>)> = sqlx::query_as(
        "SELECT action, actor_type, actor_api_key_id FROM audit_log \
         WHERE entity_type = 'lease' AND entity_id = ? ORDER BY id",
    )
    .bind(id)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(lignes.len(), 4, "{lignes:?}");
    for (action, actor_type, cle_audit) in &lignes {
        assert_eq!(actor_type, "api_key", "{action}");
        assert_eq!(*cle_audit, Some(cle_id), "{action}");
    }
}

/// AC-8 — le snapshot d'audit porte la fiche **et** ses lignes ; un `PUT` sans
/// changement n'écrit aucune entrée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn audit_porte_les_lignes_et_rien_pour_un_no_op(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    let details: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE entity_type = 'lease' AND entity_id = ? \
         AND action = 'lease.created'",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(
        (&details["unitLabel"], &details["buildingName"]),
        (&json!("Appartement 3 pièces"), &json!("Lac 4"))
    );
    assert_eq!(
        details["amounts"],
        json!([
            { "validFrom": "2020-04-01", "rentAmount": "1500.00",
              "chargesRegime": "included", "chargesAmount": null },
            { "validFrom": "2021-04-01", "rentAmount": "1550.00",
              "chargesRegime": "included", "chargesAmount": null }
        ])
    );
    let avant: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&pool)
        .await
        .unwrap();
    let (st, _) = modifier(&ctx, id, corps_put(&ctx, &b)).await;
    assert_eq!(st, 200);
    let apres: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(avant, apres, "aucune entrée pour un PUT sans changement");
}

// ============================================================
// F18 — le compte du loyer protégé par le plan comptable
// ============================================================

async fn creer_sous_compte(ctx: &Ctx, numero: &str, parent: i64) -> (u16, Value) {
    envoyer(
        ctx,
        reqwest::Method::POST,
        "/api/v1/accounts",
        Some(json!({
            "number": numero,
            "name": format!("Sous-compte {numero}"),
            "accountType": "Revenue",
            "parentId": parent,
        })),
    )
    .await
}

/// F18 — le compte du loyer ne devient pas compte de regroupement : fiche
/// active, puis fiche archivée ; `details` nomme le bail, son locataire et son
/// état ; le message dit la marche.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn regroupement_du_compte_du_loyer_refuse(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    let (st, e) = creer_sous_compte(&ctx, "3401", ctx.loyers).await;
    assert_eq!((st, code(&e)), (409, "ACCOUNT_PARENT_DESIGNATED"), "{e}");
    assert_eq!(
        e["error"]["details"],
        json!({
            "parentAccountId": ctx.loyers,
            "parentNumber": "3400",
            "designation": "lease",
            "leaseId": id,
            "objectLabel": "Lac 4, Appartement 3 pièces",
            "tenantName": "Jean Exemple",
            "active": true,
        })
    );
    let m = e["error"]["message"].as_str().unwrap();
    assert!(
        m.contains("Lac 4, Appartement 3 pièces")
            && m.contains("Jean Exemple")
            && m.contains("réactiver"),
        "{m}"
    );

    let (st, _) = geste(&ctx, id, "archive", &b["version"]).await;
    assert_eq!(st, 200);
    let (st, e) = creer_sous_compte(&ctx, "3401", ctx.loyers).await;
    assert_eq!((st, code(&e)), (409, "ACCOUNT_PARENT_DESIGNATED"), "{e}");
    assert_eq!(
        e["error"]["details"]["active"], false,
        "fiche archivée comprise"
    );
}

/// F18 — la réactivation d'un sous-compte dont le parent est le compte du loyer
/// d'un bail est refusée, avec le message de la réactivation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivation_d_un_enfant_du_compte_du_loyer_refusee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    // Un groupe et son sous-compte archivé ; le groupe redevient imputable.
    let enfant = compte(&pool, ctx.s.company_id, "3402", "Revenue").await;
    sqlx::query("UPDATE accounts SET parent_id = ?, active = FALSE WHERE id = ?")
        .bind(ctx.loyers)
        .bind(enfant)
        .execute(&pool)
        .await
        .unwrap();
    creer_ok(&ctx).await;
    let version: i32 = sqlx::query_scalar("SELECT version FROM accounts WHERE id = ?")
        .bind(enfant)
        .fetch_one(&pool)
        .await
        .unwrap();
    let (st, e) = envoyer(
        &ctx,
        reqwest::Method::PUT,
        &format!("/api/v1/accounts/{enfant}/reactivate"),
        Some(json!({ "version": version })),
    )
    .await;
    assert_eq!((st, code(&e)), (409, "ACCOUNT_PARENT_DESIGNATED"), "{e}");
    assert_eq!(e["error"]["details"]["designation"], "lease");
    let m = e["error"]["message"].as_str().unwrap();
    assert!(m.contains("3402") && m.contains("reste archivé"), "{m}");
}

/// PUT /accounts/{id} ne changeant que la devise.
async fn mettre_en_devise(ctx: &Ctx, pool: &MySqlPool, id: i64) -> (u16, Value) {
    let (name, account_type, postable, version): (String, String, bool, i32) =
        sqlx::query_as("SELECT name, account_type, postable, version FROM accounts WHERE id = ?")
            .bind(id)
            .fetch_one(pool)
            .await
            .unwrap();
    envoyer(
        ctx,
        reqwest::Method::PUT,
        &format!("/api/v1/accounts/{id}"),
        Some(json!({
            "name": name, "accountType": account_type, "role": null,
            "postable": postable, "version": version, "currency": "EUR",
        })),
    )
    .await
}

/// F18 — le compte du loyer ne passe pas en devise (`site: lease`) ; un compte
/// désigné à la fois par un article et par un bail rend `product` (ordre des
/// sites : l'article avant le bail).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn devise_du_compte_du_loyer_refusee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    multi(&pool, &ctx).await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    let (st, e) = mettre_en_devise(&ctx, &pool, ctx.loyers).await;
    assert_eq!((st, code(&e)), (409, "ACCOUNT_CURRENCY_IN_USE"), "{e}");
    assert_eq!(
        e["error"]["details"],
        json!({ "site": "lease", "leaseId": id })
    );

    let produit: i64 = sqlx::query(
        "INSERT INTO products (company_id, name, unit_price, vat_rate, default_revenue_account_id) \
         VALUES (?, 'Conseil', 10, 8.1, ?)",
    )
    .bind(ctx.s.company_id)
    .bind(ctx.loyers)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let (st, e) = mettre_en_devise(&ctx, &pool, ctx.loyers).await;
    assert_eq!((st, code(&e)), (409, "ACCOUNT_CURRENCY_IN_USE"), "{e}");
    assert_eq!(
        e["error"]["details"],
        json!({ "site": "product", "productId": produit })
    );
}

/// F18, troisième garde — le compte du loyer d'un bail n'est désigné ni compte
/// de gains, ni compte de pertes de change (`FX_ACCOUNT_INVALID`,
/// `revenueAccount`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn compte_du_loyer_refuse_comme_compte_de_change(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    creer_ok(&ctx).await;
    let c = ctx.s.company_id;
    let gain = compte(&pool, c, "6950", "Revenue").await;
    let perte = compte(&pool, c, "6960", "Expense").await;
    let transit = compte(&pool, c, "1090", "Asset").await;
    let version: i64 = sqlx::query_scalar("SELECT version FROM companies WHERE id = ?")
        .bind(c)
        .fetch_one(&pool)
        .await
        .unwrap();
    for (g, p, champ) in [
        (ctx.loyers, perte, "fxGainAccountId"),
        (gain, ctx.loyers, "fxLossAccountId"),
    ] {
        let (st, e) = envoyer(
            &ctx,
            reqwest::Method::PUT,
            "/api/v1/companies/current/currency-settings",
            Some(json!({
                "multiCurrencyEnabled": true,
                "fxGainAccountId": g,
                "fxLossAccountId": p,
                "fxTransitAccountId": transit,
                "version": version,
            })),
        )
        .await;
        assert_eq!((st, code(&e)), (400, "FX_ACCOUNT_INVALID"), "{e}");
        assert_eq!(e["error"]["details"]["field"], champ, "{e}");
        assert_eq!(e["error"]["details"]["reason"], "revenueAccount", "{e}");
    }
}

// ============================================================
// La facture garde ses messages de contact
// ============================================================

/// AC-9 — la garde du contact de la facture, extraite dans un module partagé,
/// garde ses messages et son `VALIDATION_ERROR` (figé avant l'extraction).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn facture_garde_ses_messages_de_contact(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let autre = autre_societe(&pool).await;
    let etranger = contact(&pool, autre.company_id, "Hors société").await;
    let archive = contact(&pool, ctx.s.company_id, "Ancien client").await;
    sqlx::query("UPDATE contacts SET active = FALSE WHERE id = ?")
        .bind(archive)
        .execute(&pool)
        .await
        .unwrap();
    let jour = common::jour::aujourd_hui_test().to_string();
    for (id, message) in [
        (i64::MAX, "Contact introuvable"),
        (etranger, "Contact introuvable"),
        (archive, "Contact archivé"),
    ] {
        let (st, e) = envoyer(
            &ctx,
            reqwest::Method::POST,
            "/api/v1/invoices",
            Some(json!({
                "contactId": id,
                "date": jour,
                "lines": [{ "description": "Conseil", "quantity": "1",
                            "unitPrice": "100.00", "vatRate": "0.00" }],
            })),
        )
        .await;
        assert_eq!((st, code(&e)), (400, "VALIDATION_ERROR"), "{e}");
        assert_eq!(e["error"]["message"], message, "{e}");
    }
}

// ============================================================
// Story 80-4b — ni le locataire ni l'objet ne se changent
// ============================================================

/// Exige le statut, le code et les `details` d'un refus.
fn refus((st, b): (u16, Value), statut: u16, attendu: &str, details: Value) {
    assert_eq!((st, code(&b)), (statut, attendu), "{b}");
    assert_eq!(b["error"]["details"], details, "{attendu}");
}

/// AC-11, M7 — un `PUT` qui nomme un autre locataire, même existant et actif, est
/// refusé, avant les règles du corps ; le même locataire, archivé depuis, passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn locataire_ne_se_change_pas(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    let repreneuse = contact(&pool, ctx.s.company_id, "Marie Exemple").await;
    let mut c = corps_put(&ctx, &b);
    c["contactId"] = json!(repreneuse);
    c["amounts"] = json!([]);
    refus(
        modifier(&ctx, id, c).await,
        409,
        "LEASE_TENANT_IMMUTABLE",
        json!({ "field": "contactId" }),
    );
    let relue = lire(&ctx, id).await;
    assert_eq!(
        (&relue["contact"]["id"], &relue["version"]),
        (&json!(ctx.contact), &json!(1))
    );

    sqlx::query("UPDATE contacts SET active = FALSE WHERE id = ?")
        .bind(ctx.contact)
        .execute(&pool)
        .await
        .unwrap();
    let mut c = corps_put(&ctx, &b);
    c["remark"] = json!("le même locataire");
    let (st, v2) = modifier(&ctx, id, c).await;
    assert_eq!(st, 200, "{v2}");
}

/// AC-11 — de même pour l'objet.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn objet_ne_se_change_pas(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    let mut c = corps_put(&ctx, &b);
    c["unitId"] = json!(un_objet(&ctx, "Libre").await);
    c["amounts"] = json!([]);
    refus(
        modifier(&ctx, id, c).await,
        409,
        "LEASE_UNIT_IMMUTABLE",
        json!({ "field": "unitId" }),
    );
    assert_eq!(lire(&ctx, id).await["unit"]["id"], json!(ctx.objet));
}

// ============================================================
// Story 80-4b — l'objet du bail
// ============================================================

/// Archive ou réactive l'objet (`building_units`) ou l'immeuble (`buildings`) du
/// montage.
async fn activer(ctx: &Ctx, table: &str, active: bool) {
    let id = if table == "buildings" {
        ctx.immeuble
    } else {
        ctx.objet
    };
    sqlx::query(sqlx::AssertSqlSafe(format!(
        "UPDATE {table} SET active = ? WHERE id = ?"
    )))
    .bind(active)
    .bind(id)
    .execute(&ctx.pool)
    .await
    .unwrap();
}

/// AC-10 — à la création, l'objet archivé ou celui d'un immeuble archivé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn objet_ou_immeuble_archive_refuse_a_la_creation(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    for table in ["building_units", "buildings"] {
        activer(&ctx, table, false).await;
        refus(
            creer(&ctx, corps(&ctx)).await,
            400,
            "LEASE_UNIT_ARCHIVED",
            json!({ "field": "unitId" }),
        );
        activer(&ctx, table, true).await;
    }
    assert_eq!(nombre_de_baux(&pool).await, 0);
    creer_ok(&ctx).await;
}

/// AC-10, M10 — le même refus à la réactivation, en `409` : l'état refuse.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reactivation_refusee_si_l_objet_ou_l_immeuble_est_archive(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    let (st, archivee) = geste(&ctx, id, "archive", &b["version"]).await;
    assert_eq!(st, 200, "{archivee}");
    for table in ["building_units", "buildings"] {
        activer(&ctx, table, false).await;
        refus(
            geste(&ctx, id, "reactivate", &archivee["version"]).await,
            409,
            "LEASE_UNIT_ARCHIVED",
            json!({ "unitId": ctx.objet }),
        );
        activer(&ctx, table, true).await;
    }
    let (st, r) = geste(&ctx, id, "reactivate", &archivee["version"]).await;
    assert_eq!(st, 200, "{r}");
}

/// AC-10 — l'objet et l'immeuble archivés depuis n'empêchent ni de modifier ni
/// d'archiver la fiche.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn put_d_un_bail_dont_l_objet_est_archive_admis(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    activer(&ctx, "building_units", false).await;
    activer(&ctx, "buildings", false).await;
    let mut c = corps_put(&ctx, &b);
    c["endDate"] = json!("2026-12-31");
    let (st, v2) = modifier(&ctx, id, c).await;
    assert_eq!(st, 200, "{v2}");
    let (st, r) = geste(&ctx, id, "archive", &v2["version"]).await;
    assert_eq!(st, 200, "{r}");
}

/// AC-10, M8 — un objet d'une autre société ne se distingue pas d'un objet
/// inconnu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn objet_d_une_autre_societe_refuse(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let autre = autre_societe(&pool).await;
    let immeuble = un_immeuble(&pool, autre.company_id, "Ailleurs").await;
    let etranger = un_objet_de(&pool, immeuble, "Hors société").await;
    for id in [etranger, i64::MAX] {
        let mut c = corps(&ctx);
        c["unitId"] = json!(id);
        refus(
            creer(&ctx, c).await,
            400,
            "LEASE_UNIT_INVALID",
            json!({ "field": "unitId" }),
        );
    }
    assert_eq!(nombre_de_baux(&pool).await, 0);
}

/// AC-8 — le refus de chevauchement nomme le bail en conflit dans ses `details` et
/// dans son message, avec ou sans date de fin ; à la création, au `PUT` et à la
/// réactivation. Le compte du loyer se juge avant l'objet, l'objet avant le
/// chevauchement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn chevauchement_nomme_le_bail_en_conflit(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let sans_fin = creer_ok(&ctx).await;
    let id = sans_fin["id"].as_i64().unwrap();
    let details = json!({
        "leaseId": id, "tenantName": "Jean Exemple",
        "startDate": "2020-04-01", "endDate": null, "archived": false, "invoiceId": null,
    });
    let (st, e) = creer(&ctx, corps(&ctx)).await;
    let m = e["error"]["message"].as_str().unwrap_or("").to_string();
    assert!(
        m.contains("Jean Exemple dès le 01.04.2020, sans date de fin"),
        "{m}"
    );
    refus((st, e), 409, "LEASE_UNIT_OVERLAP", details.clone());

    let mut c = corps(&ctx);
    c["rentAccountId"] = json!(i64::MAX);
    let (_, e) = creer(&ctx, c).await;
    assert_eq!(code(&e), "LEASE_ACCOUNT_INVALID", "le compte d'abord : {e}");
    activer(&ctx, "building_units", false).await;
    let (_, e) = creer(&ctx, corps(&ctx)).await;
    assert_eq!(code(&e), "LEASE_UNIT_ARCHIVED", "puis l'objet : {e}");
    activer(&ctx, "building_units", true).await;

    // Le premier bail finit ; le suivant s'enregistre, puis l'empêche de se
    // prolonger, et de se réactiver une fois prolongé en base.
    let mut c = corps_put(&ctx, &sans_fin);
    c["endDate"] = json!("2026-03-31");
    let (st, fini) = modifier(&ctx, id, c.clone()).await;
    assert_eq!(st, 200, "{fini}");
    let mut suivant = corps(&ctx);
    suivant["startDate"] = json!("2026-04-01");
    suivant["endDate"] = json!("2027-03-31");
    suivant["amounts"] = json!([{ "validFrom": "2026-04-01", "rentAmount": "1600.00" }]);
    let (st, suivant) = creer(&ctx, suivant).await;
    assert_eq!(st, 201, "{suivant}");
    let details = json!({
        "leaseId": suivant["id"], "tenantName": "Jean Exemple",
        "startDate": "2026-04-01", "endDate": "2027-03-31",
        "archived": false, "invoiceId": null,
    });
    c["version"] = fini["version"].clone();
    c["endDate"] = json!("2026-04-01");
    let (st, e) = modifier(&ctx, id, c).await;
    let m = e["error"]["message"].as_str().unwrap_or("").to_string();
    assert!(
        m.contains("Jean Exemple du 01.04.2026 au 31.03.2027"),
        "{m}"
    );
    refus((st, e), 409, "LEASE_UNIT_OVERLAP", details.clone());

    let (st, archive) = geste(&ctx, id, "archive", &fini["version"]).await;
    assert_eq!(st, 200, "{archive}");
    sqlx::query("UPDATE leases SET end_date = NULL WHERE id = ?")
        .bind(id)
        .execute(&pool)
        .await
        .unwrap();
    refus(
        geste(&ctx, id, "reactivate", &archive["version"]).await,
        409,
        "LEASE_UNIT_OVERLAP",
        details,
    );
}

/// AC-12 — un objet que porte un bail, archivé compris, ne s'efface pas ; il
/// s'archive.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn objet_loue_ne_s_efface_pas(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    let chemin = format!("/api/v1/building-units/{}", ctx.objet);
    let effacer = || {
        envoyer(
            &ctx,
            reqwest::Method::DELETE,
            &chemin,
            Some(json!({ "version": 1 })),
        )
    };
    refus(
        effacer().await,
        409,
        "BUILDING_UNIT_IN_USE",
        json!({ "leaseId": id }),
    );
    let (st, _) = geste(&ctx, id, "archive", &b["version"]).await;
    assert_eq!(st, 200);
    let (st, e) = effacer().await;
    assert!(
        e["error"]["message"]
            .as_str()
            .unwrap()
            .contains("ne se supprime pas"),
        "{e}"
    );
    refus(
        (st, e),
        409,
        "BUILDING_UNIT_IN_USE",
        json!({ "leaseId": id }),
    );
    let (st, e) = envoyer(
        &ctx,
        reqwest::Method::PUT,
        &format!("{chemin}/archive"),
        Some(json!({ "version": 1 })),
    )
    .await;
    assert_eq!(st, 200, "un objet loué s'archive : {e}");
}

/// AC-14 — la liste se trie par locataire, immeuble, objet, et se filtre par
/// immeuble et par objet.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn liste_triee_et_filtree_par_immeuble_et_objet(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let alpes = un_immeuble(&pool, ctx.s.company_id, "Alpes 1").await;
    let rez = un_objet_de(&pool, alpes, "Rez").await;
    let cave = un_objet(&ctx, "Cave").await;
    let anne = contact(&pool, ctx.s.company_id, "Anne Exemple").await;
    for (locataire, objet) in [
        (ctx.contact, ctx.objet),
        (ctx.contact, cave),
        (ctx.contact, rez),
        (anne, un_objet(&ctx, "Place 9").await),
    ] {
        let mut c = corps(&ctx);
        c["contactId"] = json!(locataire);
        c["unitId"] = json!(objet);
        let (st, b) = creer(&ctx, c).await;
        assert_eq!(st, 201, "{b}");
    }
    for (filtre, attendus) in [
        (
            String::new(),
            vec!["Place 9", "Rez", "Appartement 3 pièces", "Cave"],
        ),
        (format!("?buildingId={alpes}"), vec!["Rez"]),
        (format!("?unitId={cave}"), vec!["Cave"]),
        (format!("?buildingId={alpes}&unitId={cave}"), vec![]),
        ("?search=Alpes".into(), vec!["Rez"]),
    ] {
        let chemin = format!("/api/v1/leases{filtre}");
        let (st, l) = envoyer(&ctx, reqwest::Method::GET, &chemin, None).await;
        assert_eq!(st, 200, "{l}");
        let objets: Vec<&str> = l["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| i["unit"]["label"].as_str().unwrap())
            .collect();
        assert_eq!(objets, attendus, "{filtre}");
        assert_eq!(l["total"], attendus.len(), "le compte suit : {filtre}");
    }
}

/// AC-14 — chaque élément de la liste porte l'ordre permanent, la périodicité et
/// le régime en vigueur, comme la fiche.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_liste_porte_l_ordre_permanent(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let sans = creer_ok(&ctx).await;
    let mut c = corps(&ctx);
    c["unitId"] = json!(un_objet(&ctx, "Local").await);
    c["standingOrder"] = json!(true);
    c["billingMonths"] = json!(3);
    c["billingAnchorMonth"] = json!(2);
    c["amounts"][0]["chargesRegime"] = json!("statement");
    let (st, avec) = creer(&ctx, c).await;
    assert_eq!(st, 201, "{avec}");
    assert_eq!(avec["amounts"][1]["chargesRegime"], "statement");
    for (fiche, attendus) in [
        (&sans, json!([false, 1, 1, "included"])),
        (&avec, json!([true, 3, 2, "statement"])),
    ] {
        let id = fiche["id"].as_i64().unwrap();
        for vue in [
            fiche.clone(),
            lire(&ctx, id).await,
            dans_la_liste(&ctx, id).await,
        ] {
            assert_eq!(
                json!([
                    vue["standingOrder"],
                    vue["billingMonths"],
                    vue["billingAnchorMonth"],
                    vue["currentChargesRegime"]
                ]),
                attendus,
                "{vue}"
            );
        }
    }
}

/// Une requête illisible rend `400 VALIDATION_ERROR` en JSON, non le texte
/// d'Axum : valeur mal formée, clé répétée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn requete_de_liste_illisible_rend_400_json(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    for requete in [
        "unitId=abc",
        "buildingId=",
        "includeArchived=peut-etre",
        "limit=1&limit=2",
    ] {
        let chemin = format!("/api/v1/leases?{requete}");
        let (st, b) = envoyer(&ctx, reqwest::Method::GET, &chemin, None).await;
        assert_eq!((st, code(&b)), (400, "VALIDATION_ERROR"), "{requete} : {b}");
    }
}

/// AC-7 — l'avertissement de TVA se juge au début de la prochaine période : vu le
/// 24 décembre 2026, un bail trimestriel ancré en février se facture le 1er février
/// 2027, un bail annuel ancré en décembre le 1er décembre 2027, un bail mensuel le
/// 1er janvier. L'année 2027 n'est pas réglée : les trois avertissent ; un bail
/// trimestriel qui finit le 31 janvier 2027 n'a plus de loyer, et se tait.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avertissement_juge_au_debut_de_la_prochaine_periode(pool: MySqlPool) {
    let ctx = monter_inscrite(&pool, &[effective_convenue(2026)]).await;
    jeu_suisse(&pool, ctx.s.company_id).await;
    let option = code_au_chiffre(&pool, ctx.s.company_id, 205).await;
    for (mois, ancrage, fin, attendu) in [
        (1, 1, "2027-01-31", json!("year_not_set")),
        (3, 2, "2027-01-31", Value::Null),
        (3, 2, "2027-02-28", json!("year_not_set")),
        (12, 12, "2027-11-30", Value::Null),
        (12, 12, "2027-12-31", json!("year_not_set")),
    ] {
        let mut c = corps(&ctx);
        c["unitId"] = json!(un_objet(&ctx, &format!("{mois}, {ancrage}, {fin}")).await);
        c["vatCodeId"] = json!(option);
        c["billingMonths"] = json!(mois);
        c["billingAnchorMonth"] = json!(ancrage);
        c["endDate"] = json!(fin);
        let (st, b) = creer(&ctx, c).await;
        assert_eq!(st, 201, "{b}");
        assert_eq!(
            issue_partout(&ctx, &b).await,
            attendu,
            "tous les {mois} mois dès le mois {ancrage}, fin au {fin}"
        );
    }
}

// ============================================================
// Story 80-4b — interblocages
// ============================================================

/// Deux créations sur deux objets encore sans bail : chacune tient l'intervalle
/// d'index où l'autre insère. InnoDB annule la route, qui se rejoue et réussit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn creation_rejouee_quand_elle_perd_l_interblocage(pool: MySqlPool) {
    let capture = CaptureRejeu::installer();
    let ctx = monter(&pool).await;
    let voisin = un_objet(&ctx, "Voisin").await;
    let mut a = transaction_lourde(&pool).await;
    let baux: Vec<i64> = sqlx::query_scalar(
        "SELECT id FROM leases FORCE INDEX (idx_leases_unit) \
         WHERE unit_id = ? AND active = TRUE LOCK IN SHARE MODE",
    )
    .bind(voisin)
    .fetch_all(&mut *a)
    .await
    .unwrap();
    assert!(baux.is_empty());
    let route = creer(&ctx, corps(&ctx));
    let autre_creation = async {
        attendre_une_requete_en_cours(&pool, &["INSERT INTO leases"], || false).await;
        sqlx::query(
            "INSERT INTO leases (company_id, contact_id, unit_id, start_date, rent_account_id) \
             VALUES (?, ?, ?, '2020-04-01', ?)",
        )
        .bind(ctx.s.company_id)
        .bind(ctx.contact)
        .bind(voisin)
        .bind(ctx.loyers)
        .execute(&mut *a)
        .await
        .expect("la transaction lourde gagne le cycle");
        a.commit().await.unwrap();
    };
    let ((st, b), ()) = tokio::join!(route, autre_creation);
    assert_eq!(st, 201, "{b}");
    assert_eq!(nombre_de_baux(&pool).await, 2, "les deux baux existent");
    capture.exiger_un_rejeu("leases::create");
}

/// L'archivage tient la fiche puis demande son entrée d'index ; le contrôle d'un
/// autre bail de l'objet tient l'entrée puis demande la fiche. L'archivage perd,
/// se rejoue et réussit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn archivage_rejoue_quand_il_perd_l_interblocage(pool: MySqlPool) {
    let capture = CaptureRejeu::installer();
    let ctx = monter(&pool).await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    let mut a = transaction_lourde(&pool).await;
    // Colonnes de l'index seulement : la fiche elle-même n'est pas encore prise.
    sqlx::query(
        "SELECT id FROM leases FORCE INDEX (idx_leases_unit) \
         WHERE unit_id = ? AND active = TRUE LOCK IN SHARE MODE",
    )
    .bind(ctx.objet)
    .fetch_one(&mut *a)
    .await
    .unwrap();
    let version = b["version"].clone();
    let route = geste(&ctx, id, "archive", &version);
    let controle = async {
        attendre_une_requete_en_cours(&pool, &["UPDATE leases"], || false).await;
        sqlx::query("SELECT start_date FROM leases WHERE id = ? LOCK IN SHARE MODE")
            .bind(id)
            .fetch_one(&mut *a)
            .await
            .expect("la transaction lourde gagne le cycle");
        a.rollback().await.unwrap();
    };
    let ((st, r), ()) = tokio::join!(route, controle);
    assert_eq!((st, &r["active"]), (200, &json!(false)), "{r}");
    capture.exiger_un_rejeu("leases::archive");
}

// ============================================================
// Story 80-1c — le code TVA du bail (contrat et contrôle du code)
// ============================================================

/// Installe le jeu suisse dans la société du montage.
async fn jeu_suisse(pool: &MySqlPool, company_id: i64) {
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_codes::install_swiss_set_in_tx(&mut tx, company_id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
}

/// Le code de vente du jeu au chiffre `chiffre` (230 : loyers exclus ; 205 :
/// option), retrouvé par son genre et son chiffre, jamais par son nom.
async fn code_au_chiffre(pool: &MySqlPool, company_id: i64, chiffre: i16) -> i64 {
    sqlx::query_scalar(
        "SELECT id FROM vat_codes WHERE company_id = ? AND kind = 'sale' AND form_box = ? \
         AND jurisdiction = 'CH'",
    )
    .bind(company_id)
    .bind(chiffre)
    .fetch_one(pool)
    .await
    .expect("un seul code de vente à ce chiffre dans le jeu")
}

async fn desactiver_code(pool: &MySqlPool, code: i64) {
    sqlx::query("UPDATE vat_codes SET active = FALSE WHERE id = ?")
        .bind(code)
        .execute(pool)
        .await
        .unwrap();
}

async fn dernier_audit(pool: &MySqlPool, id: i64) -> (String, Value) {
    sqlx::query_as(
        "SELECT action, details_json FROM audit_log \
         WHERE entity_type = 'lease' AND entity_id = ? ORDER BY id DESC LIMIT 1",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// AC-5 — sans code : `201`, `vatCodeId` `null` ; avec le code « exclu » :
/// `201`, le code rendu, et l'audit porte `vatCodeId` et le code court.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn creation_sans_code_puis_avec_le_code_exclu(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    jeu_suisse(&pool, ctx.s.company_id).await;
    let sans = creer_ok(&ctx).await;
    assert_eq!(sans["vatCodeId"], Value::Null);

    let exclu = code_au_chiffre(&pool, ctx.s.company_id, 230).await;
    let mut c = corps(&ctx);
    c["unitId"] = json!(un_objet(&ctx, "Local commercial").await);
    c["vatCodeId"] = json!(exclu);
    let (st, avec) = creer(&ctx, c).await;
    assert_eq!(st, 201, "{avec}");
    assert_eq!(avec["vatCodeId"], json!(exclu));
    let (action, details) = dernier_audit(&pool, avec["id"].as_i64().unwrap()).await;
    assert_eq!(action, "lease.created");
    assert_eq!(details["vatCodeId"], json!(exclu));
    let court: String = sqlx::query_scalar("SELECT code FROM vat_codes WHERE id = ?")
        .bind(exclu)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(details["vatCode"], json!(court));

    // La liste porte le même code que la fiche.
    let (st, l) = envoyer(&ctx, reqwest::Method::GET, "/api/v1/leases", None).await;
    assert_eq!(st, 200, "{l}");
    let item = l["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == avec["id"])
        .expect("le bail codé dans la liste");
    assert_eq!(item["vatCodeId"], json!(exclu));
}

/// AC-6 — les trois refus du code, aux codes d'erreur de TVA existants, avec
/// `details { field: "vatCodeId", vatCodeId }` et les messages du bail ; rien
/// n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_du_code_tva_a_la_creation(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    jeu_suisse(&pool, ctx.s.company_id).await;
    let achat = common::tva::code(
        &pool,
        ctx.s.company_id,
        ("ACHAT-BAIL", "CH"),
        "purchase",
        None,
        Some("normal"),
    )
    .await;
    let inactif = common::tva::code(
        &pool,
        ctx.s.company_id,
        ("VENTE-OFF", "CH"),
        "sale",
        None,
        None,
    )
    .await;
    desactiver_code(&pool, inactif).await;
    let autre = autre_societe(&pool).await;
    let ailleurs = common::tva::code(
        &pool,
        autre.company_id,
        ("VENTE-AUTRE", "CH"),
        "sale",
        None,
        None,
    )
    .await;

    for (id, attendu, message) in [
        (
            achat,
            "VAT_SALE_CODE_EXPECTED",
            "Ce code TVA n’est pas un code de vente : un bail porte un code de vente ou hors champ.",
        ),
        (
            inactif,
            "VAT_CODE_INACTIVE",
            "Ce code TVA est désactivé : choisissez un code actif.",
        ),
        (
            ailleurs,
            "VAT_CODE_NOT_FOUND",
            "Ce code TVA est inconnu dans la société.",
        ),
    ] {
        let mut c = corps(&ctx);
        c["vatCodeId"] = json!(id);
        let (st, b) = creer(&ctx, c).await;
        assert_eq!((st, code(&b)), (400, attendu), "{b}");
        assert_eq!(
            b["error"]["details"],
            json!({ "field": "vatCodeId", "vatCodeId": id })
        );
        assert_eq!(b["error"]["message"], message, "message propre au bail");
    }
    assert_eq!(nombre_de_baux(&pool).await, 0);
}

/// AC-7 — ordre des refus au `POST` : le locataire avant le code, le code avant
/// le compte du loyer.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ordre_des_refus_locataire_code_compte(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let mut c = corps(&ctx);
    c["contactId"] = json!(987_654_321_i64);
    c["vatCodeId"] = json!(987_654_321_i64);
    c["rentAccountId"] = json!(987_654_321_i64);
    let (st, b) = creer(&ctx, c.clone()).await;
    assert_eq!((st, code(&b)), (400, "LEASE_TENANT_INVALID"), "{b}");
    c["contactId"] = json!(ctx.contact);
    let (st, b) = creer(&ctx, c.clone()).await;
    assert_eq!((st, code(&b)), (400, "VAT_CODE_NOT_FOUND"), "{b}");
    c["vatCodeId"] = Value::Null;
    let (st, b) = creer(&ctx, c).await;
    assert_eq!((st, code(&b)), (400, "LEASE_ACCOUNT_INVALID"), "{b}");
}

/// AC-7 — ordre des refus au `PUT`, celui du guide de l'API : le locataire,
/// l'objet, les règles, puis le code s'il change, puis le compte du loyer s'il
/// change.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ordre_des_refus_au_put(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let fiche = creer_ok(&ctx).await;
    let id = fiche["id"].as_i64().unwrap();
    let mut c = corps_put(&ctx, &fiche);
    c["contactId"] = json!(987_654_321_i64);
    c["unitId"] = json!(987_654_321_i64);
    c["noticeMonths"] = json!(25);
    c["vatCodeId"] = json!(987_654_321_i64);
    c["rentAccountId"] = json!(987_654_321_i64);
    let (st, b) = modifier(&ctx, id, c.clone()).await;
    assert_eq!((st, code(&b)), (409, "LEASE_TENANT_IMMUTABLE"), "{b}");
    c["contactId"] = json!(ctx.contact);
    let (st, b) = modifier(&ctx, id, c.clone()).await;
    assert_eq!((st, code(&b)), (409, "LEASE_UNIT_IMMUTABLE"), "{b}");
    c["unitId"] = json!(ctx.objet);
    let (st, b) = modifier(&ctx, id, c.clone()).await;
    assert_eq!((st, code(&b)), (400, "LEASE_FIELD_INVALID"), "{b}");
    c["noticeMonths"] = json!(3);
    let (st, b) = modifier(&ctx, id, c.clone()).await;
    assert_eq!((st, code(&b)), (400, "VAT_CODE_NOT_FOUND"), "{b}");
    c["vatCodeId"] = Value::Null;
    let (st, b) = modifier(&ctx, id, c).await;
    assert_eq!((st, code(&b)), (400, "LEASE_ACCOUNT_INVALID"), "{b}");
}

/// AC-6, Q-N2 — le code ne se contrôle que s'il change : un code désactivé
/// **après** l'enregistrement se garde (`200`) ; passer à un autre code
/// désactivé est refusé. Mutation M-change.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn code_desactive_depuis_se_garde_au_put(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    jeu_suisse(&pool, ctx.s.company_id).await;
    let exclu = code_au_chiffre(&pool, ctx.s.company_id, 230).await;
    let mut c = corps(&ctx);
    c["vatCodeId"] = json!(exclu);
    let (st, b) = creer(&ctx, c).await;
    assert_eq!(st, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    desactiver_code(&pool, exclu).await;

    let mut c = corps_put(&ctx, &b);
    c["vatCodeId"] = json!(exclu);
    c["remark"] = json!("autre remarque");
    let (st, garde) = modifier(&ctx, id, c).await;
    assert_eq!(st, 200, "le code inchangé n'est pas recontrôlé : {garde}");
    assert_eq!(garde["vatCodeId"], json!(exclu));
    // T7 — le code désactivé se garde, avec son avertissement, sur la réponse
    // de l'écriture, la fiche et la liste.
    assert_eq!(garde["vatCodeIssue"], "inactive");
    assert_eq!(lire(&ctx, id).await["vatCodeIssue"], "inactive");
    assert_eq!(dans_la_liste(&ctx, id).await["vatCodeIssue"], "inactive");

    let autre = common::tva::code(
        &pool,
        ctx.s.company_id,
        ("VENTE-OFF", "CH"),
        "sale",
        None,
        None,
    )
    .await;
    desactiver_code(&pool, autre).await;
    let mut c = corps_put(&ctx, &garde);
    c["vatCodeId"] = json!(autre);
    let (st, e) = modifier(&ctx, id, c).await;
    assert_eq!((st, code(&e)), (400, "VAT_CODE_INACTIVE"), "{e}");
    assert_eq!(
        e["error"]["details"],
        json!({ "field": "vatCodeId", "vatCodeId": autre })
    );
}

/// AC-5, M4 — `PUT` sans `vatCodeId`, puis avec `vatCodeId: null`, sur un bail
/// codé : `200`, le code s'efface, `version` + 1 et audit `before`/`after`.
/// Un corps qui porte encore `vatRate` n'a pas d'effet.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn put_sans_code_ou_a_null_efface_le_code(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    jeu_suisse(&pool, ctx.s.company_id).await;
    let exclu = code_au_chiffre(&pool, ctx.s.company_id, 230).await;
    for nul_explicite in [false, true] {
        let mut c = corps(&ctx);
        c["unitId"] = json!(un_objet(&ctx, &format!("Objet {nul_explicite}")).await);
        c["vatCodeId"] = json!(exclu);
        // Un ancien client : `vatRate` est ignoré, sans refus.
        c["vatRate"] = json!("7.70");
        let (st, b) = creer(&ctx, c.clone()).await;
        assert_eq!(st, 201, "{b}");
        assert!(b.get("vatRate").is_none(), "{b}");
        let id = b["id"].as_i64().unwrap();

        c["version"] = b["version"].clone();
        for champ in ["parties", "familyHome", "jointLiability"] {
            c[champ] = b[champ].clone();
        }
        if nul_explicite {
            c["vatCodeId"] = Value::Null;
        } else {
            c.as_object_mut().unwrap().remove("vatCodeId");
        }
        let (st, apres) = modifier(&ctx, id, c).await;
        assert_eq!(st, 200, "{apres}");
        assert_eq!(apres["vatCodeId"], Value::Null, "le code s'efface");
        assert_eq!(apres["version"], 2);
        let (action, details) = dernier_audit(&pool, id).await;
        assert_eq!(action, "lease.updated");
        assert_eq!(details["before"]["vatCodeId"], json!(exclu));
        assert_eq!(details["after"]["vatCodeId"], Value::Null);
    }
}

/// AC-3 — le code porté par un bail, **archivé compris**, est employé : `inUse`
/// vaut `true` dans la liste des codes, et sa suppression est refusée
/// (`409 VAT_CODE_IN_USE`). Mutation M-emploi.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_code_d_un_bail_est_employe(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    kesh_db::test_fixtures::mark_onboarding_complete(&pool)
        .await
        .unwrap();
    let propre = common::tva::code(
        &pool,
        ctx.s.company_id,
        ("LOYER-X", "CH"),
        "sale",
        None,
        None,
    )
    .await;
    let en_usage = |l: &Value| -> bool {
        l.as_array()
            .unwrap()
            .iter()
            .find(|c| c["id"] == json!(propre))
            .expect("le code dans la liste")["inUse"]
            .as_bool()
            .unwrap()
    };
    let (st, l) = envoyer(&ctx, reqwest::Method::GET, "/api/v1/vat-codes", None).await;
    assert_eq!(st, 200, "{l}");
    assert!(!en_usage(&l), "aucun emploi avant le bail");

    let mut c = corps(&ctx);
    c["vatCodeId"] = json!(propre);
    let (st, b) = creer(&ctx, c).await;
    assert_eq!(st, 201, "{b}");
    let (st, _) = geste(&ctx, b["id"].as_i64().unwrap(), "archive", &b["version"]).await;
    assert_eq!(st, 200);

    let (_, l) = envoyer(&ctx, reqwest::Method::GET, "/api/v1/vat-codes", None).await;
    assert!(en_usage(&l), "le code d'un bail archivé est employé");
    let version = l
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == json!(propre))
        .unwrap()["version"]
        .clone();
    let (st, e) = envoyer(
        &ctx,
        reqwest::Method::DELETE,
        &format!("/api/v1/vat-codes/{propre}"),
        Some(json!({ "version": version })),
    )
    .await;
    assert_eq!((st, code(&e)), (409, "VAT_CODE_IN_USE"), "{e}");
}

// ============================================================
// Story 80-1c — `vatCodeIssue`, jugé à la date du prochain loyer (T2 : bail
// sans code ; T7 : bail codé, en fin de fichier)
// ============================================================

use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};

/// Le 24 décembre 2026, 11 h à Zurich : le prochain loyer est celui du
/// 1er janvier 2027.
fn le_24_decembre_2026() -> chrono::DateTime<Utc> {
    common::tva::instant("2026-12-24T10:00:00Z")
}

/// Méthode effective, contre-prestations convenues.
fn effective_convenue(year: i32) -> common::tva::Annee {
    (
        year,
        VatMethod::Effective,
        VatPeriodicity::Quarterly,
        VatConsideration::Agreed,
    )
}

/// Un montage au 24 décembre 2026, la société inscrite dès 2020 avec les
/// années données.
async fn monter_inscrite(pool: &MySqlPool, annees: &[common::tva::Annee]) -> Ctx {
    let ctx = monter_a(pool, Some(le_24_decembre_2026())).await;
    common::tva::inscrire(pool, ctx.s.company_id, common::tva::d(2020, 1, 1), annees).await;
    ctx
}

async fn lire(ctx: &Ctx, id: i64) -> Value {
    let (st, b) = envoyer(
        ctx,
        reqwest::Method::GET,
        &format!("/api/v1/leases/{id}"),
        None,
    )
    .await;
    assert_eq!(st, 200, "{b}");
    b
}

/// L'élément de la liste (archivées comprises) pour la fiche `id`.
async fn dans_la_liste(ctx: &Ctx, id: i64) -> Value {
    let (st, l) = envoyer(
        ctx,
        reqwest::Method::GET,
        "/api/v1/leases?includeArchived=true",
        None,
    )
    .await;
    assert_eq!(st, 200, "{l}");
    l["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|i| i["id"] == json!(id))
        .expect("la fiche dans la liste")
        .clone()
}

/// AC-8 — bail sans code d'une société en méthode effective et
/// contre-prestations convenues : `code_required` tant que le compte du loyer
/// n'a pas de code par défaut **utilisable** (actif, de vente, sans catégorie
/// de taux). La liste porte le même avertissement que la fiche. Mutation
/// M-défaut.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bail_sans_code_avertit_selon_le_defaut_du_compte(pool: MySqlPool) {
    let ctx = monter_inscrite(&pool, &[effective_convenue(2026), effective_convenue(2027)]).await;
    jeu_suisse(&pool, ctx.s.company_id).await;

    // Compte du loyer sans code par défaut.
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    assert_eq!(b["vatCodeId"], Value::Null);
    assert_eq!(b["vatCodeIssue"], "code_required", "réponse du POST : {b}");
    assert_eq!(lire(&ctx, id).await["vatCodeIssue"], "code_required");
    assert_eq!(
        dans_la_liste(&ctx, id).await["vatCodeIssue"],
        "code_required"
    );

    // Défaut au code des loyers exclus, actif : plus d'avertissement.
    let exclu = code_au_chiffre(&pool, ctx.s.company_id, 230).await;
    common::tva_contrepartie::defaut_du_compte(&pool, ctx.loyers, Some(exclu)).await;
    assert_eq!(lire(&ctx, id).await["vatCodeIssue"], Value::Null);
    assert_eq!(dans_la_liste(&ctx, id).await["vatCodeIssue"], Value::Null);

    // Défaut à un code d'une catégorie de taux : la ligne d'un bail sans code
    // est à 0 %, la proposition ne serait pas posée.
    let a_taux = common::tva::code(
        &pool,
        ctx.s.company_id,
        ("VENTE-TAUX", "CH"),
        "sale",
        None,
        Some("normal"),
    )
    .await;
    common::tva_contrepartie::defaut_du_compte(&pool, ctx.loyers, Some(a_taux)).await;
    assert_eq!(lire(&ctx, id).await["vatCodeIssue"], "code_required");

    // Défaut désactivé.
    common::tva_contrepartie::defaut_du_compte(&pool, ctx.loyers, Some(exclu)).await;
    desactiver_code(&pool, exclu).await;
    assert_eq!(lire(&ctx, id).await["vatCodeIssue"], "code_required");

    // Les écritures rendent le champ, elles aussi.
    let mut c = corps_put(&ctx, &b);
    c["remark"] = json!("autre remarque");
    let (st, apres) = modifier(&ctx, id, c).await;
    assert_eq!(st, 200, "{apres}");
    assert_eq!(apres["vatCodeIssue"], "code_required");
}

/// Le `vatCodeIssue` d'un bail sans code (compte sans code par défaut), au
/// 24 décembre 2026, pour une société aux années données.
async fn issue_du_bail_sans_code(pool: &MySqlPool, annees: &[common::tva::Annee]) -> Value {
    let ctx = monter_inscrite(pool, annees).await;
    let b = creer_ok(&ctx).await;
    lire(&ctx, b["id"].as_i64().unwrap()).await["vatCodeIssue"].clone()
}

/// AC-8 — la TDFN en contre-prestations convenues exige aussi un code.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bail_sans_code_avertit_en_tdfn(pool: MySqlPool) {
    let tdfn = (
        2027,
        VatMethod::NetTaxRate,
        VatPeriodicity::HalfYearly,
        VatConsideration::Agreed,
    );
    assert_eq!(
        issue_du_bail_sans_code(&pool, &[effective_convenue(2026), tdfn]).await,
        "code_required"
    );
}

/// AC-8 — de même la méthode effective en contre-prestations reçues.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bail_sans_code_avertit_en_contre_prestations_recues(pool: MySqlPool) {
    let recues = (
        2027,
        VatMethod::Effective,
        VatPeriodicity::Quarterly,
        VatConsideration::Received,
    );
    assert_eq!(
        issue_du_bail_sans_code(&pool, &[effective_convenue(2026), recues]).await,
        "code_required"
    );
}

/// AC-8, angle mort (iii) — l'année du prochain loyer (2027) non réglée :
/// aucun avertissement, alors que l'année du jour (2026) l'est.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bail_sans_code_sans_avertissement_si_l_annee_du_loyer_n_est_pas_reglee(pool: MySqlPool) {
    assert_eq!(
        issue_du_bail_sans_code(&pool, &[effective_convenue(2026)]).await,
        Value::Null
    );
}

/// AC-8, Q-N5 — un bail archivé ne porte aucun avertissement ; réactivé, il le
/// retrouve. Mutation M-archivé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bail_archive_sans_avertissement_puis_reactive(pool: MySqlPool) {
    let ctx = monter_inscrite(&pool, &[effective_convenue(2026), effective_convenue(2027)]).await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    assert_eq!(b["vatCodeIssue"], "code_required");

    let (st, archive) = geste(&ctx, id, "archive", &b["version"]).await;
    assert_eq!(st, 200, "{archive}");
    assert_eq!(
        archive["vatCodeIssue"],
        Value::Null,
        "réponse de l'archivage"
    );
    assert_eq!(lire(&ctx, id).await["vatCodeIssue"], Value::Null);
    assert_eq!(dans_la_liste(&ctx, id).await["vatCodeIssue"], Value::Null);

    let (st, reactive) = geste(&ctx, id, "reactivate", &archive["version"]).await;
    assert_eq!(st, 200, "{reactive}");
    assert_eq!(reactive["vatCodeIssue"], "code_required");
    assert_eq!(lire(&ctx, id).await["vatCodeIssue"], "code_required");
}

/// AC-8, Q-N5 — un bail terminé, ou qui le sera avant le prochain 1er, ne
/// porte aucun avertissement ; une fin le jour même du prochain loyer, si.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bail_termine_sans_avertissement(pool: MySqlPool) {
    let ctx = monter_inscrite(&pool, &[effective_convenue(2026), effective_convenue(2027)]).await;
    for (objet, fin, attendu) in [
        ("Terminé", "2025-12-31", Value::Null),
        ("Finit avant le 1er", "2026-12-31", Value::Null),
        ("Finit le 1er", "2027-01-01", json!("code_required")),
    ] {
        let mut c = corps(&ctx);
        c["unitId"] = json!(un_objet(&ctx, objet).await);
        c["endDate"] = json!(fin);
        let (st, b) = creer(&ctx, c).await;
        assert_eq!(st, 201, "{b}");
        assert_eq!(b["vatCodeIssue"], attendu, "fin au {fin}");
        assert_eq!(
            dans_la_liste(&ctx, b["id"].as_i64().unwrap()).await["vatCodeIssue"],
            attendu,
            "fin au {fin}, dans la liste"
        );
    }
}

/// AC-8, point 5 — l'avertissement se juge **à la date du prochain loyer**,
/// non au jour même : une société en méthode effective et contre-prestations
/// convenues dont l'inscription finit le 31 décembre 2026, années 2026 et 2027
/// réglées. Le 24 décembre, le prochain loyer (1er janvier) tombe hors
/// inscription : aucun avertissement — au jour même, le bail porterait
/// `code_required`, ce que montre le témoin du 24 novembre (prochain loyer le
/// 1er décembre, encore inscrit). Mutation M-jour.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn avertissement_juge_au_prochain_loyer(pool: MySqlPool) {
    let ctx = monter_a(&pool, Some(le_24_decembre_2026())).await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_settings::create_registration_in_tx(
        &mut tx,
        ctx.s.company_id,
        &kesh_db::entities::VatRegistrationFields {
            registered_from: common::tva::d(2020, 1, 1),
            registered_to: Some(common::tva::d(2026, 12, 31)),
            vat_number: "CHE123456789".into(),
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    for year in [2026, 2027] {
        sqlx::query(
            "INSERT INTO vat_years (company_id, year, method, periodicity, consideration) \
             VALUES (?, ?, 'effective', 'quarterly', 'agreed')",
        )
        .bind(ctx.s.company_id)
        .bind(year)
        .execute(&pool)
        .await
        .unwrap();
    }

    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    assert_eq!(
        b["vatCodeIssue"],
        Value::Null,
        "le 24 décembre, le loyer du 1er janvier est hors inscription : {b}"
    );
    assert_eq!(dans_la_liste(&ctx, id).await["vatCodeIssue"], Value::Null);

    // Témoin : le même bail, vu le 24 novembre (prochain loyer le 1er décembre).
    let novembre = Ctx {
        pool: pool.clone(),
        app: spawn_app_a(
            pool.clone(),
            Some(common::tva::instant("2026-11-24T10:00:00Z")),
        )
        .await,
        jwt: ctx.jwt.clone(),
        s: ctx.s.clone(),
        contact: ctx.contact,
        loyers: ctx.loyers,
        immeuble: ctx.immeuble,
        objet: ctx.objet,
    };
    assert_eq!(lire(&novembre, id).await["vatCodeIssue"], "code_required");
}

// ============================================================
// Story 80-1c, T7 — `vatCodeIssue` d'un bail codé
// ============================================================

/// Crée un bail au code `vat_code` (objet `objet`) ; rend la fiche créée.
async fn creer_au_code(ctx: &Ctx, objet: &str, vat_code: i64) -> Value {
    let mut c = corps(ctx);
    c["unitId"] = json!(un_objet(ctx, objet).await);
    c["vatCodeId"] = json!(vat_code);
    let (st, b) = creer(ctx, c).await;
    assert_eq!(st, 201, "{b}");
    b
}

/// L'avertissement d'une fiche, le même sur la réponse de la création, la
/// fiche relue et la liste.
async fn issue_partout(ctx: &Ctx, cree: &Value) -> Value {
    let id = cree["id"].as_i64().unwrap();
    let issue = cree["vatCodeIssue"].clone();
    assert_eq!(lire(ctx, id).await["vatCodeIssue"], issue, "fiche relue");
    assert_eq!(dans_la_liste(ctx, id).await["vatCodeIssue"], issue, "liste");
    issue
}

fn annee(year: i32, method: VatMethod, consideration: VatConsideration) -> common::tva::Annee {
    (year, method, VatPeriodicity::HalfYearly, consideration)
}

/// AC-8 — le code de l'option (chiffre 205) chez une société sans inscription
/// au prochain loyer : la fiche s'enregistre (`201`, rien ne bloque la saisie)
/// et porte `not_registered` ; le code des loyers exclus n'en porte pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn option_sans_inscription_avertit_not_registered(pool: MySqlPool) {
    let ctx = monter_a(&pool, Some(le_24_decembre_2026())).await;
    jeu_suisse(&pool, ctx.s.company_id).await;
    let option = code_au_chiffre(&pool, ctx.s.company_id, 205).await;
    let exclu = code_au_chiffre(&pool, ctx.s.company_id, 230).await;

    let b = creer_au_code(&ctx, "Local opté", option).await;
    assert_eq!(issue_partout(&ctx, &b).await, "not_registered");
    let b = creer_au_code(&ctx, "Logement", exclu).await;
    assert_eq!(issue_partout(&ctx, &b).await, Value::Null);
}

/// AC-8, Q-N3 — société inscrite, année du prochain loyer (2027) non réglée :
/// le code de l'option porte `year_not_set` ; le code des loyers exclus n'en
/// porte pas (angle mort (iii)).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn option_annee_non_reglee_avertit_year_not_set(pool: MySqlPool) {
    let ctx = monter_inscrite(&pool, &[effective_convenue(2026)]).await;
    jeu_suisse(&pool, ctx.s.company_id).await;
    let option = code_au_chiffre(&pool, ctx.s.company_id, 205).await;
    let exclu = code_au_chiffre(&pool, ctx.s.company_id, 230).await;

    let b = creer_au_code(&ctx, "Local opté", option).await;
    assert_eq!(issue_partout(&ctx, &b).await, "year_not_set");
    let b = creer_au_code(&ctx, "Logement", exclu).await;
    assert_eq!(issue_partout(&ctx, &b).await, Value::Null);
}

/// AC-8 — société inscrite en méthode effective, années réglées : le code de
/// l'option ne porte aucun avertissement (témoin des tests de ce bloc) ;
/// archivé, un bail au code désactivé n'en porte pas non plus, et le retrouve
/// à la réactivation (Q-N5).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn option_en_methode_effective_sans_avertissement(pool: MySqlPool) {
    let ctx = monter_inscrite(&pool, &[effective_convenue(2026), effective_convenue(2027)]).await;
    jeu_suisse(&pool, ctx.s.company_id).await;
    let option = code_au_chiffre(&pool, ctx.s.company_id, 205).await;

    let b = creer_au_code(&ctx, "Local opté", option).await;
    assert_eq!(issue_partout(&ctx, &b).await, Value::Null);

    desactiver_code(&pool, option).await;
    let id = b["id"].as_i64().unwrap();
    assert_eq!(lire(&ctx, id).await["vatCodeIssue"], "inactive");
    let (st, archive) = geste(&ctx, id, "archive", &b["version"]).await;
    assert_eq!(st, 200, "{archive}");
    assert_eq!(archive["vatCodeIssue"], Value::Null, "bail archivé");
    assert_eq!(dans_la_liste(&ctx, id).await["vatCodeIssue"], Value::Null);
    let (st, reactive) = geste(&ctx, id, "reactivate", &archive["version"]).await;
    assert_eq!(st, 200, "{reactive}");
    assert_eq!(reactive["vatCodeIssue"], "inactive");
}

/// AC-8, AC-17 (M5) — société inscrite, méthode de l'année du prochain loyer
/// hors des méthodes du code : `not_valid_for_method`. **Ordre imposé** : le
/// code est créé restreint par l'API **avant** d'être posé sur le bail (un code
/// employé a ses méthodes figées).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn code_hors_methode_avertit_not_valid_for_method(pool: MySqlPool) {
    let ctx = monter_inscrite(&pool, &[effective_convenue(2026), effective_convenue(2027)]).await;
    kesh_db::test_fixtures::mark_onboarding_complete(&pool)
        .await
        .unwrap();
    let (st, restreint) = envoyer(
        &ctx,
        reqwest::Method::POST,
        "/api/v1/vat-codes",
        Some(json!({
            "code": "LOYER-TDFN",
            "label": "Loyer exclu, TDFN seule",
            "kind": "sale",
            "formBox": 230,
            "methods": ["net_tax_rate"],
        })),
    )
    .await;
    assert_eq!(st, 201, "{restreint}");
    let restreint = restreint["id"].as_i64().unwrap();

    let b = creer_au_code(&ctx, "Local", restreint).await;
    assert_eq!(issue_partout(&ctx, &b).await, "not_valid_for_method");
}

/// AC-8, C1 — le code de l'option (chiffre 205) chez une société en TDFN, puis
/// au taux forfaitaire : `not_valid_for_method`, alors que le code du jeu vaut
/// pour les trois méthodes (art. 77 al. 3 et 97 al. 3 OTVA). Un code imposable
/// ordinaire valable pour les trois méthodes le porte aussi tant qu'il n'a pas
/// d'activité.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn option_en_tdfn_et_au_forfait_avertit_not_valid_for_method(pool: MySqlPool) {
    // 2026 en TDFN ; 2027, année du prochain loyer, au taux forfaitaire : le
    // témoin du 24 novembre juge le loyer du 1er décembre 2026.
    let ctx = monter_inscrite(
        &pool,
        &[
            annee(2026, VatMethod::NetTaxRate, VatConsideration::Agreed),
            annee(2027, VatMethod::FlatRate, VatConsideration::Agreed),
        ],
    )
    .await;
    jeu_suisse(&pool, ctx.s.company_id).await;
    let option = code_au_chiffre(&pool, ctx.s.company_id, 205).await;
    let ordinaire = common::tva::code(
        &pool,
        ctx.s.company_id,
        ("VENTE-ORD", "CH"),
        "sale",
        None,
        Some("normal"),
    )
    .await;

    // Au taux forfaitaire (loyer du 1er janvier 2027).
    let b = creer_au_code(&ctx, "Local opté", option).await;
    assert_eq!(issue_partout(&ctx, &b).await, "not_valid_for_method");
    let o = creer_au_code(&ctx, "Place de parc", ordinaire).await;
    // Une vente imposable sans activité n'est pas admise non plus, jusqu'à ce que le
    // code en reçoive une.
    assert_eq!(issue_partout(&ctx, &o).await, "not_valid_for_method");
    common::tva::donner_une_activite(&pool, ctx.s.company_id, ordinaire).await;
    assert_eq!(
        lire(&ctx, o["id"].as_i64().unwrap()).await["vatCodeIssue"],
        Value::Null
    );

    // En TDFN (loyer du 1er décembre 2026, vu le 24 novembre).
    let novembre = Ctx {
        pool: pool.clone(),
        app: spawn_app_a(
            pool.clone(),
            Some(common::tva::instant("2026-11-24T10:00:00Z")),
        )
        .await,
        jwt: ctx.jwt.clone(),
        s: ctx.s.clone(),
        contact: ctx.contact,
        loyers: ctx.loyers,
        immeuble: ctx.immeuble,
        objet: ctx.objet,
    };
    let id = b["id"].as_i64().unwrap();
    assert_eq!(
        lire(&novembre, id).await["vatCodeIssue"],
        "not_valid_for_method"
    );
    let id = o["id"].as_i64().unwrap();
    assert_eq!(lire(&novembre, id).await["vatCodeIssue"], Value::Null);
}

/// Un montage au 24 décembre 2026 : inscription du 1er janvier 2020 au `au`,
/// années `annees` en méthode effective et contre-prestations convenues ; rend
/// l'avertissement d'un bail au code de l'option.
async fn issue_de_l_option(pool: &MySqlPool, au: chrono::NaiveDate, annees: &[i32]) -> Value {
    let ctx = monter_a(pool, Some(le_24_decembre_2026())).await;
    let mut tx = pool.begin().await.unwrap();
    kesh_db::repositories::vat_settings::create_registration_in_tx(
        &mut tx,
        ctx.s.company_id,
        &kesh_db::entities::VatRegistrationFields {
            registered_from: common::tva::d(2020, 1, 1),
            registered_to: Some(au),
            vat_number: "CHE123456789".into(),
        },
    )
    .await
    .unwrap();
    tx.commit().await.unwrap();
    for year in annees {
        sqlx::query(
            "INSERT INTO vat_years (company_id, year, method, periodicity, consideration) \
             VALUES (?, ?, 'effective', 'quarterly', 'agreed')",
        )
        .bind(ctx.s.company_id)
        .bind(year)
        .execute(pool)
        .await
        .unwrap();
    }
    jeu_suisse(pool, ctx.s.company_id).await;
    let option = code_au_chiffre(pool, ctx.s.company_id, 205).await;
    let b = creer_au_code(&ctx, "Local opté", option).await;
    issue_partout(&ctx, &b).await
}

/// AC-8, M4, point 5 — bornes du prochain loyer (1er janvier 2027, vu le
/// 24 décembre 2026) : une inscription finie le 31 décembre 2026 rend
/// `not_registered`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn borne_inscription_finie_la_veille_du_prochain_loyer(pool: MySqlPool) {
    assert_eq!(
        issue_de_l_option(&pool, common::tva::d(2026, 12, 31), &[2026, 2027]).await,
        "not_registered"
    );
}

/// Bornes — une inscription qui finit le jour du prochain loyer le couvre
/// encore : aucun avertissement.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn borne_inscription_qui_finit_le_jour_du_prochain_loyer(pool: MySqlPool) {
    assert_eq!(
        issue_de_l_option(&pool, common::tva::d(2027, 1, 1), &[2026, 2027]).await,
        Value::Null
    );
}

/// Bornes — la même inscription, l'année 2027 non réglée (2026 réglée) :
/// `year_not_set`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn borne_annee_du_prochain_loyer_non_reglee(pool: MySqlPool) {
    assert_eq!(
        issue_de_l_option(&pool, common::tva::d(2027, 1, 1), &[2026]).await,
        "year_not_set"
    );
}

/// AC-8, T2 (revue de code, passe 2, M1) — un bail à venir se juge au 1er du
/// mois de son entrée, non au prochain 1er. Société inscrite, 2026 et 2027
/// réglées, 2028 non réglée ; vu le 24 décembre 2026, deux baux au code de
/// l'option dans **la même liste** : l'un en cours (jugé au 1er janvier 2027 :
/// aucun avertissement), l'autre entrant le 15 mars 2028 (jugé au
/// 1er mars 2028 : `year_not_set`). Juger le second à la date du jour, ou
/// prendre pour l'un le statut de l'autre date, change l'une des deux valeurs.
/// Mutations S1 (`start_date` → `today`) et S2 (statut pris sans sa date) de
/// `routes/leases.rs::vat_code_issues`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn bail_a_venir_juge_au_premier_du_mois_de_l_entree(pool: MySqlPool) {
    let ctx = monter_inscrite(&pool, &[effective_convenue(2026), effective_convenue(2027)]).await;
    jeu_suisse(&pool, ctx.s.company_id).await;
    let option = code_au_chiffre(&pool, ctx.s.company_id, 205).await;

    let en_cours = creer_au_code(&ctx, "Local opté", option).await;
    let mut c = corps(&ctx);
    c["unitId"] = json!(un_objet(&ctx, "Local opté, à venir").await);
    c["vatCodeId"] = json!(option);
    c["startDate"] = json!("2028-03-15");
    c["lastAdjustmentDate"] = Value::Null;
    c["depositHeld"] = json!(false);
    c["depositAmount"] = Value::Null;
    c["depositBank"] = Value::Null;
    c["depositDate"] = Value::Null;
    c["amounts"] = json!([{ "validFrom": "2028-03-15", "rentAmount": "1800.00" }]);
    let (st, a_venir) = creer(&ctx, c).await;
    assert_eq!(st, 201, "{a_venir}");

    // Une seule lecture de la liste : les deux dates de jugement y coexistent.
    let (st, l) = envoyer(
        &ctx,
        reqwest::Method::GET,
        "/api/v1/leases?includeArchived=true",
        None,
    )
    .await;
    assert_eq!(st, 200, "{l}");
    let issue_de = |fiche: &Value| {
        l["items"]
            .as_array()
            .unwrap()
            .iter()
            .find(|i| i["id"] == fiche["id"])
            .expect("la fiche dans la liste")["vatCodeIssue"]
            .clone()
    };
    assert_eq!(issue_de(&en_cours), Value::Null, "bail en cours, liste");
    assert_eq!(issue_de(&a_venir), "year_not_set", "bail à venir, liste");

    // La fiche relue et la réponse de la création disent de même.
    assert_eq!(a_venir["vatCodeIssue"], "year_not_set", "réponse du POST");
    let id = a_venir["id"].as_i64().unwrap();
    assert_eq!(lire(&ctx, id).await["vatCodeIssue"], "year_not_set");
    let id = en_cours["id"].as_i64().unwrap();
    assert_eq!(lire(&ctx, id).await["vatCodeIssue"], Value::Null);
}

// ============================================================
// Story 116-3 — les personnes du bail
// ============================================================

/// Un corps de création avec les personnes `(contact, rôle)`.
fn corps_avec(ctx: &Ctx, personnes: &[(i64, &str)]) -> Value {
    let mut c = corps(ctx);
    c["parties"] = personnes_json(personnes);
    c
}

fn personnes_json(personnes: &[(i64, &str)]) -> Value {
    personnes
        .iter()
        .map(|(c, r)| json!({ "contactId": c, "role": r }))
        .collect()
}

async fn archiver_contact(ctx: &Ctx, id: i64) {
    sqlx::query("UPDATE contacts SET active = FALSE WHERE id = ?")
        .bind(id)
        .execute(&ctx.pool)
        .await
        .unwrap();
}

/// Le même refus à la création et à la modification d'une fiche sans personne ; rien
/// ne s'écrit.
async fn refuse_partout(ctx: &Ctx, parties: Value, attendu: &str, details: Value) {
    let avant = nombre_de_baux(&ctx.pool).await;
    let mut c = corps(ctx);
    c["unitId"] = json!(un_objet(ctx, &format!("Refus {avant}")).await);
    c["parties"] = parties.clone();
    refus(creer(ctx, c.clone()).await, 400, attendu, details.clone());
    assert_eq!(nombre_de_baux(&ctx.pool).await, avant);
    c["parties"] = json!([]);
    let (st, fiche) = creer(ctx, c).await;
    assert_eq!(st, 201, "{fiche}");
    let mut c = corps_put(ctx, &fiche);
    c["parties"] = parties;
    let id = fiche["id"].as_i64().unwrap();
    refus(modifier(ctx, id, c).await, 400, attendu, details);
    let relue = lire(ctx, id).await;
    assert_eq!(
        (&relue["version"], &relue["parties"]),
        (&json!(1), &json!([]))
    );
}

/// AC-3 — les champs sont facultatifs à la création ; la réponse nomme chaque personne
/// et dit si son contact est archivé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn personnes_rendues_avec_la_fiche(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let b = creer_ok(&ctx).await;
    assert_eq!(
        (&b["parties"], &b["familyHome"], &b["jointLiability"]),
        (&json!([]), &json!(false), &Value::Null),
        "facultatifs à la création"
    );
    let anne = contact(&pool, ctx.s.company_id, "Anne Exemple").await;
    let garant = contact(&pool, ctx.s.company_id, "Garant SA").await;
    let id = b["id"].as_i64().unwrap();
    let mut c = corps_put(&ctx, &b);
    c["parties"] = personnes_json(&[(garant, "guarantor"), (anne, "tenant")]);
    c["familyHome"] = json!(true);
    c["jointLiability"] = json!(true);
    let (st, v2) = modifier(&ctx, id, c).await;
    assert_eq!(st, 200, "{v2}");
    archiver_contact(&ctx, garant).await;
    let relue = lire(&ctx, id).await;
    assert_eq!(
        relue["parties"],
        json!([
            { "contactId": garant, "name": "Garant SA", "role": "guarantor", "active": false },
            { "contactId": anne, "name": "Anne Exemple", "role": "tenant", "active": true },
        ])
    );
    assert_eq!(
        (
            &relue["familyHome"],
            &relue["jointLiability"],
            &relue["contact"]["id"]
        ),
        (&json!(true), &json!(true), &json!(ctx.contact))
    );
}

/// AC-3 — la liste ne porte ni les personnes, ni les aide-mémoire.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn liste_sans_parties(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let anne = contact(&pool, ctx.s.company_id, "Anne Exemple").await;
    let (st, b) = creer(&ctx, corps_avec(&ctx, &[(anne, "tenant")])).await;
    assert_eq!(st, 201, "{b}");
    let item = dans_la_liste(&ctx, b["id"].as_i64().unwrap()).await;
    for champ in ["parties", "familyHome", "jointLiability"] {
        assert!(
            !cles(&item).contains(&champ.to_string()),
            "{champ} : {item}"
        );
    }
}

/// Un `PUT` sans `champ` : refusé en le nommant, rien d'effacé.
async fn put_sans_un_champ(ctx: &Ctx, champ: &str) {
    let anne = contact(&ctx.pool, ctx.s.company_id, "Anne Exemple").await;
    let mut c = corps_avec(ctx, &[(anne, "spouse")]);
    c["familyHome"] = json!(true);
    c["jointLiability"] = json!(true);
    let (st, b) = creer(ctx, c).await;
    assert_eq!(st, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let mut c = corps_put(ctx, &b);
    c.as_object_mut().unwrap().remove(champ).expect("montage");
    c["remark"] = json!("changée");
    let (st, e) = modifier(ctx, id, c).await;
    let message = e["error"]["message"].as_str().unwrap_or("").to_string();
    assert!(message.contains(champ), "le message nomme le champ : {e}");
    refus(
        (st, e),
        400,
        "LEASE_FIELD_INVALID",
        json!({ "field": champ }),
    );
    assert_eq!(lire(ctx, id).await, b, "rien ne s'écrit ni ne s'efface");
}

/// AC-3, M3.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn put_sans_parties_refuse(pool: MySqlPool) {
    put_sans_un_champ(&monter(&pool).await, "parties").await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn put_sans_family_home_refuse(pool: MySqlPool) {
    put_sans_un_champ(&monter(&pool).await, "familyHome").await;
}

/// AC-3, M7 — `jointLiability` absent est refusé ; `null` efface la valeur.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn put_sans_joint_liability_refuse_et_null_admis(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    put_sans_un_champ(&ctx, "jointLiability").await;
    let (_, l) = envoyer(&ctx, reqwest::Method::GET, "/api/v1/leases", None).await;
    let id = l["items"][0]["id"].as_i64().unwrap();
    let fiche = lire(&ctx, id).await;
    assert_eq!(fiche["jointLiability"], true, "montage");
    let mut c = corps_put(&ctx, &fiche);
    c["jointLiability"] = Value::Null;
    let (st, v2) = modifier(&ctx, id, c).await;
    assert_eq!((st, &v2["jointLiability"]), (200, &Value::Null), "{v2}");
    assert_eq!(v2["version"], 2);
}

/// AC-5 — rôle inconnu, casse comprise, avec le rang de la personne.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn role_inconnu_refuse(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let anne = contact(&pool, ctx.s.company_id, "Anne Exemple").await;
    let luc = contact(&pool, ctx.s.company_id, "Luc Exemple").await;
    for inconnu in ["Tenant", "owner"] {
        refuse_partout(
            &ctx,
            personnes_json(&[(anne, "tenant"), (luc, inconnu)]),
            "LEASE_FIELD_INVALID",
            json!({ "field": "role", "partyIndex": 1 }),
        )
        .await;
    }
}

/// AC-5, M1 — un contact d'une autre société, ou qui n'existe pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contact_d_une_autre_societe_refuse(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let anne = contact(&pool, ctx.s.company_id, "Anne Exemple").await;
    let b = autre_societe(&pool).await;
    let etranger = contact(&pool, b.company_id, "Étranger").await;
    for inconnu in [etranger, 999_999] {
        refuse_partout(
            &ctx,
            personnes_json(&[(anne, "tenant"), (inconnu, "guarantor")]),
            "LEASE_PARTY_INVALID",
            json!({ "field": "contactId", "partyIndex": 1 }),
        )
        .await;
    }
}

/// AC-5 — un contact archivé ne s'ajoute pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contact_archive_ajoute_refuse(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let anne = contact(&pool, ctx.s.company_id, "Anne Exemple").await;
    archiver_contact(&ctx, anne).await;
    refuse_partout(
        &ctx,
        personnes_json(&[(anne, "tenant")]),
        "LEASE_PARTY_ARCHIVED",
        json!({ "field": "contactId", "partyIndex": 0 }),
    )
    .await;
}

/// AC-5, M5 — une personne archivée depuis reste, même quand on en ajoute une autre ou
/// qu'on change son rôle ; retirée, elle ne revient pas.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contact_archive_deja_lie_admis(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let anne = contact(&pool, ctx.s.company_id, "Anne Exemple").await;
    let luc = contact(&pool, ctx.s.company_id, "Luc Exemple").await;
    let (st, b) = creer(&ctx, corps_avec(&ctx, &[(anne, "tenant")])).await;
    assert_eq!(st, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    archiver_contact(&ctx, anne).await;
    let mut c = corps_put(&ctx, &b);
    c["parties"] = personnes_json(&[(anne, "spouse"), (luc, "guarantor")]);
    let (st, v2) = modifier(&ctx, id, c).await;
    assert_eq!(st, 200, "{v2}");
    assert_eq!(v2["parties"][0]["active"], false);
    let mut c = corps_put(&ctx, &v2);
    c["parties"] = personnes_json(&[(luc, "guarantor")]);
    let (st, v3) = modifier(&ctx, id, c).await;
    assert_eq!(st, 200, "{v3}");
    let mut c = corps_put(&ctx, &v3);
    c["parties"] = personnes_json(&[(luc, "guarantor"), (anne, "spouse")]);
    refus(
        modifier(&ctx, id, c).await,
        400,
        "LEASE_PARTY_ARCHIVED",
        json!({ "field": "contactId", "partyIndex": 1 }),
    );
}

/// AC-5 — deux fois le même contact, sous deux rôles : la seconde ligne est nommée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn personne_en_double_refusee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let anne = contact(&pool, ctx.s.company_id, "Anne Exemple").await;
    let luc = contact(&pool, ctx.s.company_id, "Luc Exemple").await;
    refuse_partout(
        &ctx,
        personnes_json(&[(anne, "tenant"), (luc, "guarantor"), (anne, "spouse")]),
        "LEASE_PARTY_DUPLICATE",
        json!({ "field": "contactId", "partyIndex": 2 }),
    )
    .await;
}

/// AC-5 — le destinataire des factures n'est pas une personne de la liste.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn destinataire_parmi_les_personnes_refuse(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    refuse_partout(
        &ctx,
        personnes_json(&[(ctx.contact, "tenant")]),
        "LEASE_PARTY_IS_TENANT",
        json!({ "field": "contactId", "partyIndex": 0 }),
    )
    .await;
}

/// AC-5 — vingt personnes passent, vingt et une non.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn plus_de_vingt_personnes_refusees(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let mut toutes = Vec::new();
    for i in 0..21 {
        toutes.push((
            contact(&pool, ctx.s.company_id, &format!("Occupant {i}")).await,
            "occupant",
        ));
    }
    refuse_partout(
        &ctx,
        personnes_json(&toutes),
        "LEASE_PARTY_TOO_MANY",
        json!({ "field": "parties" }),
    )
    .await;
    let (st, b) = creer(&ctx, corps_avec(&ctx, &toutes[..20])).await;
    assert_eq!(st, 201, "{b}");
    assert_eq!(b["parties"].as_array().unwrap().len(), 20);
}

/// AC-5 — une contrainte que la route n'a pas vue venir rend le refus de la règle, avec
/// son rang, jamais 500. Le déclencheur joue la course : il remplace, à l'insertion, le
/// contact reçu par `NEW.contact_id`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn course_sur_un_doublon_refus_et_non_500(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let anne = contact(&pool, ctx.s.company_id, "Anne Exemple").await;
    let luc = contact(&pool, ctx.s.company_id, "Luc Exemple").await;
    let b = creer_ok(&ctx).await;
    let id = b["id"].as_i64().unwrap();
    for (force, attendu) in [
        (anne, "LEASE_PARTY_DUPLICATE"),
        (999_999, "LEASE_PARTY_INVALID"),
    ] {
        sqlx::raw_sql(sqlx::AssertSqlSafe(format!(
            "CREATE TRIGGER t_course BEFORE INSERT ON lease_parties FOR EACH ROW \
             SET NEW.contact_id = IF(NEW.contact_id = {luc}, {force}, NEW.contact_id)"
        )))
        .execute(&pool)
        .await
        .unwrap();
        let mut c = corps_put(&ctx, &b);
        c["parties"] = personnes_json(&[(anne, "tenant"), (luc, "guarantor")]);
        refus(
            modifier(&ctx, id, c).await,
            400,
            attendu,
            json!({ "field": "contactId", "partyIndex": 1 }),
        );
        sqlx::raw_sql("DROP TRIGGER t_course")
            .execute(&pool)
            .await
            .unwrap();
    }
    assert_eq!(lire(&ctx, id).await, b, "rien ne s'écrit");
}

/// AC-7 — une fiche archivée est figée, ses personnes comprises.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fiche_archivee_figee(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let anne = contact(&pool, ctx.s.company_id, "Anne Exemple").await;
    let (_, b) = creer(&ctx, corps_avec(&ctx, &[(anne, "tenant")])).await;
    let id = b["id"].as_i64().unwrap();
    let (st, archivee) = geste(&ctx, id, "archive", &b["version"]).await;
    assert_eq!(st, 200, "{archivee}");
    assert_eq!(archivee["parties"], b["parties"], "les personnes restent");
    let mut c = corps_put(&ctx, &archivee);
    c["parties"] = json!([]);
    refus(
        modifier(&ctx, id, c).await,
        409,
        "LEASE_ARCHIVED",
        json!({}),
    );
    assert_eq!(lire(&ctx, id).await["parties"], b["parties"]);
}

/// AC-8 — l'avant et l'après de l'audit portent les personnes et les aide-mémoire.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn audit_porte_les_personnes(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let anne = contact(&pool, ctx.s.company_id, "Anne Exemple").await;
    let luc = contact(&pool, ctx.s.company_id, "Luc Exemple").await;
    let (_, b) = creer(&ctx, corps_avec(&ctx, &[(anne, "tenant")])).await;
    let id = b["id"].as_i64().unwrap();
    let note = |c: i64, nom: &str, role: &str| json!([{ "contactId": c, "contactName": nom, "role": role }]);
    let (action, d) = dernier_audit(&pool, id).await;
    assert_eq!(action, "lease.created");
    assert_eq!(d["parties"], note(anne, "Anne Exemple", "tenant"));
    let mut c = corps_put(&ctx, &b);
    c["parties"] = personnes_json(&[(luc, "guarantor")]);
    c["familyHome"] = json!(true);
    c["jointLiability"] = json!(false);
    let (st, v2) = modifier(&ctx, id, c).await;
    assert_eq!(st, 200, "{v2}");
    let (action, d) = dernier_audit(&pool, id).await;
    assert_eq!(action, "lease.updated");
    let (avant, apres) = (&d["before"], &d["after"]);
    assert_eq!(avant["parties"], note(anne, "Anne Exemple", "tenant"));
    assert_eq!(apres["parties"], note(luc, "Luc Exemple", "guarantor"));
    assert_eq!(
        (&avant["familyHome"], &avant["jointLiability"]),
        (&json!(false), &Value::Null)
    );
    assert_eq!(
        (&apres["familyHome"], &apres["jointLiability"]),
        (&json!(true), &json!(false))
    );
}
