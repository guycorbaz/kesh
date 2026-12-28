//! Story tva1-1a (AC-10, AC-11, AC-12, AC-16) — les routes `/api/v1/vat-codes`
//! et `GET /api/v1/vat-rates` sans taux échu, à une date sur demande.
//!
//! Couvre : installation du jeu suisse et son idempotence (audit écrit une seule
//! fois), liste triée, CRUD et verrou optimiste, refus en `400 VALIDATION_ERROR`
//! qui nomment le champ (extracteur), doublon à la casse près, codes employés et
//! équivalences, RBAC et clés d'API, deux sociétés, #394.

mod common;

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{TimeDelta, Utc};
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::address::StructuredAddress;
use kesh_db::entities::{Language, NewCompany, NewUser, OrgType, Role};
use kesh_db::repositories::{companies, users, vat_rates};
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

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
        "mysql://test".into(),
        "admin".into(),
        "e2e-test-password".into(),
        std::str::from_utf8(TEST_JWT_SECRET).unwrap().to_string(),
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

/// Une société avec ses quatre taux de 2024 et son administrateur.
struct Societe {
    id: i64,
    jwt: String,
}

async fn societe(pool: &MySqlPool, nom: &str, admin: &str) -> Societe {
    let id = create_company(pool, nom).await;
    let mut tx = pool.begin().await.unwrap();
    vat_rates::seed_default_swiss_rates_in_tx(&mut tx, id)
        .await
        .unwrap();
    tx.commit().await.unwrap();
    let user = create_user(pool, admin, Role::Admin, id).await;
    Societe {
        id,
        jwt: forge_jwt(user, "Admin", id),
    }
}

async fn montage(pool: &MySqlPool) -> (TestApp, Societe) {
    kesh_db::test_fixtures::mark_onboarding_complete(pool)
        .await
        .unwrap();
    let s = societe(pool, "Acme SA", "admin").await;
    (spawn_app(pool.clone()).await, s)
}

async fn send(
    app: &TestApp,
    method: reqwest::Method,
    path: &str,
    token: &str,
    body: Option<Value>,
) -> (u16, Value) {
    let mut req = app
        .client
        .request(method, app.url(path))
        .header("Authorization", format!("Bearer {token}"));
    if let Some(b) = body {
        req = req.json(&b);
    }
    let resp = req.send().await.unwrap();
    let status = resp.status().as_u16();
    let text = resp.text().await.unwrap();
    let v = if text.is_empty() {
        Value::Null
    } else {
        serde_json::from_str(&text).unwrap_or(Value::String(text))
    };
    (status, v)
}

async fn get(app: &TestApp, path: &str, token: &str) -> (u16, Value) {
    send(app, reqwest::Method::GET, path, token, None).await
}

async fn post(app: &TestApp, path: &str, token: &str, body: Value) -> (u16, Value) {
    send(app, reqwest::Method::POST, path, token, Some(body)).await
}

async fn put(app: &TestApp, path: &str, token: &str, body: Value) -> (u16, Value) {
    send(app, reqwest::Method::PUT, path, token, Some(body)).await
}

async fn delete(app: &TestApp, path: &str, token: &str, body: Option<Value>) -> (u16, Value) {
    send(app, reqwest::Method::DELETE, path, token, body).await
}

fn code_body(code: &str, kind: &str, form_box: Option<i64>, cat: Option<&str>) -> Value {
    json!({
        "code": code,
        "label": format!("Libellé {code}"),
        "kind": kind,
        "formBox": form_box,
        "rateCategory": cat,
        "methods": ["effective"],
    })
}

fn erreur(body: &Value) -> (&str, &str) {
    (
        body["error"]["code"].as_str().unwrap_or(""),
        body["error"]["message"].as_str().unwrap_or(""),
    )
}

async fn compter_audit(pool: &MySqlPool, action: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = ?")
        .bind(action)
        .fetch_one(pool)
        .await
        .unwrap()
}

// ---------------------------------------------------------------------------
// Installation du jeu suisse, liste, #394
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_jeu_s_installe_une_fois_et_se_liste_trie(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let (st, r) = post(&app, "/api/v1/vat-codes/swiss-set", &s.jwt, json!({})).await;
    assert_eq!(st, 200, "{r}");
    // Trente codes depuis la Story 85-7a (C-0-17 : l'achat sans impôt préalable),
    // trente et un depuis la Story 85-6b1 (`PSETRUE`).
    assert_eq!(r["codesInstalled"].as_array().unwrap().len(), 31);
    // Story 83-4a (AC-14) : aucun ancien code à retirer sur une société neuve.
    assert_eq!(r["codesRetired"], json!([]));
    assert_eq!(r["ratesInstalled"].as_array().unwrap().len(), 4);
    assert_eq!(r["ratesInstalled"][0]["validFrom"], "2018-01-01");
    assert!(r.get("companyId").is_none());
    assert_eq!(
        compter_audit(&pool, "vat_code.swiss_set_installed").await,
        1
    );
    let details: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'vat_code.swiss_set_installed'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(details["codes_installed"].as_array().unwrap().len(), 31);
    assert_eq!(details["codes_retired"], json!([]));

    // Second appel : rien d'installé, aucune entrée de plus.
    let (st, r2) = post(&app, "/api/v1/vat-codes/swiss-set", &s.jwt, json!({})).await;
    assert_eq!(st, 200);
    assert!(r2["codesInstalled"].as_array().unwrap().is_empty());
    assert_eq!(r2["codesSkipped"].as_array().unwrap().len(), 31);
    assert!(
        r2["ratesSkipped"]
            .as_array()
            .unwrap()
            .iter()
            .all(|t| t["reason"] == "exists")
    );
    assert_eq!(
        compter_audit(&pool, "vat_code.swiss_set_installed").await,
        1
    );

    let (st, list) = get(&app, "/api/v1/vat-codes", &s.jwt).await;
    assert_eq!(st, 200);
    let list = list.as_array().unwrap();
    assert_eq!(list.len(), 31);
    let ordre: Vec<(&str, &str)> = list
        .iter()
        .map(|c| (c["kind"].as_str().unwrap(), c["code"].as_str().unwrap()))
        .collect();
    let rang = |k: &str| {
        ["sale", "purchase", "acquisition", "outside", "correction"]
            .iter()
            .position(|x| *x == k)
            .unwrap()
    };
    let mut trie = ordre.clone();
    trie.sort_by(|a, b| {
        rang(a.0)
            .cmp(&rang(b.0))
            .then(a.1.as_bytes().cmp(b.1.as_bytes()))
    });
    assert_eq!(ordre, trie);
    // Story 81-1c (AC-17) : les ventes s'ouvrent sur `DIMCP` (code octet par octet).
    assert_eq!(ordre[0], ("sale", "DIMCP"));
    for c in list {
        assert!(c.get("companyId").is_none());
        // Story 81-1c (AC-4, AC-12) : la juridiction, toujours ; sans `date`, aucun `atDate`.
        assert_eq!(c["jurisdiction"], "CH");
        assert!(c.get("atDate").is_none());
        assert!(!c["methods"].as_array().unwrap().is_empty());
        assert_eq!(c["inUse"], false);
        assert_eq!(c["deductiblePct"], "100.00");
        assert!(c["equivalences"].as_array().unwrap().is_empty());
        assert!(c["label"].as_str().unwrap().starts_with("vat-code-std-"));
    }

    // #394 : exonéré, exclu, hors champ — chacun son code, sans catégorie, des
    // chiffres distincts.
    let trouve = |code: &str| list.iter().find(|c| c["code"] == code).unwrap();
    let mut chiffres = Vec::new();
    for code in ["EXPORT", "EXCLU", "SUBV", "DONS"] {
        let c = trouve(code);
        assert!(c["rateCategory"].is_null(), "{code}");
        chiffres.push(c["formBox"].as_i64().unwrap());
    }
    chiffres.dedup();
    assert_eq!(chiffres, [220, 230, 900, 910]);
    assert_eq!(trouve("EXPORT")["kind"], "sale");
    assert_eq!(trouve("SUBV")["kind"], "outside");
    // Story 85-7a (registre C-0-17) : l'achat sans impôt préalable — genre
    // `purchase`, ni chiffre ni catégorie, toutes méthodes.
    let sansip = trouve("SANSIP");
    assert_eq!(sansip["kind"], "purchase");
    assert!(sansip["formBox"].is_null());
    assert!(sansip["rateCategory"].is_null());
    assert_eq!(sansip["methods"].as_array().unwrap().len(), 3);
    // Chiffre dérivé : non posé ; une acquisition porte le chiffre de sa déduction
    // (Story 83-4a, AC-11), retrouvée par genre, chiffre et catégorie.
    assert!(trouve("TVA")["formBox"].is_null());
    let acquisitions: Vec<(i64, &str)> = list
        .iter()
        .filter(|c| c["kind"] == "acquisition")
        .map(|c| {
            (
                c["formBox"].as_i64().unwrap(),
                c["rateCategory"].as_str().unwrap(),
            )
        })
        .collect();
    assert_eq!(acquisitions.len(), 4);
    for attendu in [
        (400, "normal"),
        (400, "reduced"),
        (405, "normal"),
        (405, "reduced"),
    ] {
        assert!(acquisitions.contains(&attendu), "{attendu:?}");
    }
    let (st, body) = post(
        &app,
        "/api/v1/vat-codes",
        &s.jwt,
        code_body("X0", "sale", None, Some("exempt")),
    )
    .await;
    assert_eq!(st, 400);
    let (code, msg) = erreur(&body);
    assert_eq!(code, "VALIDATION_ERROR");
    assert!(msg.starts_with("rateCategory"), "{msg}");
}

// ---------------------------------------------------------------------------
// CRUD, verrou optimiste, doublon, audit
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn crud_doublon_et_verrou_optimiste(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let (st, c) = post(
        &app,
        "/api/v1/vat-codes",
        &s.jwt,
        code_body(" TVA ", "sale", None, Some("normal")),
    )
    .await;
    assert_eq!(st, 201, "{c}");
    assert_eq!(c["code"], "TVA");
    assert_eq!(c["version"], 0);
    assert_eq!(c["jurisdiction"], "CH");
    let id = c["id"].as_i64().unwrap();
    assert_eq!(compter_audit(&pool, "vat_code.created").await, 1);

    for doublon in ["TVA", "tva", "Tva"] {
        let (st, body) = post(
            &app,
            "/api/v1/vat-codes",
            &s.jwt,
            code_body(doublon, "sale", None, Some("normal")),
        )
        .await;
        assert_eq!(st, 409, "{doublon}");
        assert_eq!(erreur(&body).0, "VAT_CODE_DUPLICATE");
    }

    let mut maj = code_body("TVA", "sale", None, Some("reduced"));
    maj["label"] = json!("Vente réduite");
    maj["version"] = json!(5);
    let (st, body) = put(
        &app,
        &format!("/api/v1/vat-codes/{id}"),
        &s.jwt,
        maj.clone(),
    )
    .await;
    assert_eq!(st, 409);
    assert_eq!(erreur(&body).0, "OPTIMISTIC_LOCK_CONFLICT");
    maj["version"] = json!(0);
    let (st, body) = put(&app, &format!("/api/v1/vat-codes/{id}"), &s.jwt, maj).await;
    assert_eq!(st, 200, "{body}");
    assert_eq!(body["rateCategory"], "reduced");
    assert_eq!(body["version"], 1);
    assert_eq!(compter_audit(&pool, "vat_code.updated").await, 1);

    // DELETE sans corps : 400 VALIDATION_ERROR (extracteur).
    let (st, body) = delete(&app, &format!("/api/v1/vat-codes/{id}"), &s.jwt, None).await;
    assert_eq!(st, 400);
    assert_eq!(erreur(&body).0, "VALIDATION_ERROR");
    let (st, _) = delete(
        &app,
        &format!("/api/v1/vat-codes/{id}"),
        &s.jwt,
        Some(json!({ "version": 1 })),
    )
    .await;
    assert_eq!(st, 204);
    assert_eq!(compter_audit(&pool, "vat_code.deleted").await, 1);
    let (_, list) = get(&app, "/api/v1/vat-codes?includeInactive=true", &s.jwt).await;
    assert!(list.as_array().unwrap().is_empty());
}

// --- Story 86-1b (AC-2, AC-3, AC-9-bis) : le code d'activité ------------------

/// Une activité de la société, posée en SQL (les routes des activités sont du
/// temps 2 de la story).
async fn activite_sql(pool: &MySqlPool, company_id: i64, numero: &str, active: bool) -> i64 {
    sqlx::query(
        "INSERT INTO vat_activities (company_id, activity_number, label, active) \
         VALUES (?, ?, 'Conseil', ?)",
    )
    .bind(company_id)
    .bind(numero)
    .bind(active)
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

/// Un code de vente sans chiffre (catégorie `normal`), posé en SQL hors de
/// `valider_code` : `(effective, net_tax_rate, flat_rate)`, juridiction, activité.
async fn vente_sql(
    pool: &MySqlPool,
    company_id: i64,
    code: &str,
    methodes: (bool, bool, bool),
    jurisdiction: &str,
    activity_id: Option<i64>,
) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, rate_category, \
         valid_effective, valid_net_tax_rate, valid_flat_rate, activity_id) \
         VALUES (?, ?, ?, ?, 'sale', 'normal', ?, ?, ?, ?) RETURNING id",
    )
    .bind(company_id)
    .bind(jurisdiction)
    .bind(code)
    .bind(format!("Libellé {code}"))
    .bind(methodes.0)
    .bind(methodes.1)
    .bind(methodes.2)
    .bind(activity_id)
    .fetch_one(pool)
    .await
    .unwrap()
}

/// Rend le code `cible` **employé** : un autre code de la société en fait son
/// équivalent `net_tax_rate` (posé en SQL).
async fn employer(pool: &MySqlPool, company_id: i64, cible: i64) {
    let autre: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective) \
         VALUES (?, CONCAT('EMP', ?), 'Emploi', 'sale', 'normal', TRUE) RETURNING id",
    )
    .bind(company_id)
    .bind(cible)
    .fetch_one(pool)
    .await
    .unwrap();
    sqlx::query(
        "INSERT INTO vat_code_equivalences (code_id, method, equivalent_code_id) \
         VALUES (?, 'net_tax_rate', ?)",
    )
    .bind(autre)
    .bind(cible)
    .execute(pool)
    .await
    .unwrap();
}

async fn activite_du_code(pool: &MySqlPool, id: i64) -> Option<i64> {
    sqlx::query_scalar("SELECT activity_id FROM vat_codes WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn version_du_code(pool: &MySqlPool, id: i64) -> i32 {
    sqlx::query_scalar("SELECT version FROM vat_codes WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Corps d'un code de vente TDFN (`net_tax_rate` seule), sans `activityId`.
fn corps_tdfn(code: &str) -> Value {
    let mut b = code_body(code, "sale", None, Some("normal"));
    b["methods"] = json!(["net_tax_rate"]);
    b
}

fn assert_refus(st: u16, body: &Value, champ: &str) {
    assert_eq!((st, erreur(body).0), (400, "VALIDATION_ERROR"), "{body}");
    assert!(
        erreur(body).1.starts_with(&format!("{champ} :")),
        "attendu {champ} : {body}"
    );
}

/// Story 86-1b (AC-2, AC-3, Q-1b-1) — `activityId` au `POST`, au `PUT` et à la
/// lecture : absent au `POST` = aucune activité ; au `PUT`, absent garde la valeur
/// enregistrée, `null` la retire (refusé pour un code d'activité :
/// `ActivityRequired`), un nombre la pose ; les règles du code d'activité au `POST`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_put_garde_le_code_d_activite_enregistre(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let a = activite_sql(&pool, s.id, "12345", true).await;
    let b = activite_sql(&pool, s.id, "23456", true).await;

    // `POST` d'une vente effective sans `activityId` : aucune activité, `null` rendu.
    let (st, c) = post(
        &app,
        "/api/v1/vat-codes",
        &s.jwt,
        code_body("EFF", "sale", None, Some("normal")),
    )
    .await;
    assert_eq!(st, 201, "{c}");
    assert!(c.get("activityId").is_some_and(Value::is_null), "{c}");

    // `POST` d'une vente TDFN sans activité : `ActivityRequired`, champ `activityId`.
    let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, corps_tdfn("SANS")).await;
    assert_refus(st, &r, "activityId");
    let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, {
        let mut x = corps_tdfn("NUL");
        x["activityId"] = Value::Null;
        x
    })
    .await;
    assert_refus(st, &r, "activityId");
    // Un code d'activité valide en `effective` : `ActivityMethods`, champ `methods`.
    let mut x = code_body("EFFACT", "sale", None, Some("normal"));
    x["activityId"] = json!(a);
    let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, x).await;
    assert_refus(st, &r, "methods");
    // Une activité sur une vente à chiffre (205) : `ActivityNotTaxableSale`.
    let mut x = corps_tdfn("OPT");
    x["formBox"] = json!(205);
    x["activityId"] = json!(a);
    let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, x).await;
    assert_refus(st, &r, "activityId");
    // Identifiant non positif : refus de forme.
    for n in [0, -1] {
        let mut x = corps_tdfn("ZERO");
        x["activityId"] = json!(n);
        let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, x).await;
        assert_refus(st, &r, "activityId");
    }
    assert_eq!(compter_audit(&pool, "vat_code.created").await, 1);

    // `POST` d'un code d'activité : `201`, `activityId` rendu, à l'audit.
    let mut x = corps_tdfn("ACT");
    x["activityId"] = json!(a);
    let (st, c) = post(&app, "/api/v1/vat-codes", &s.jwt, x).await;
    assert_eq!(st, 201, "{c}");
    assert_eq!(c["activityId"], a);
    let id = c["id"].as_i64().unwrap();
    let snap: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'vat_code.created' AND entity_id = ?",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(snap["activity_id"], a, "{snap}");
    let (_, l) = get(&app, "/api/v1/vat-codes", &s.jwt).await;
    let lu = l
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == id)
        .unwrap();
    assert_eq!(lu["activityId"], a);
    let chemin = format!("/api/v1/vat-codes/{id}");

    // `PUT` de libellé sans `activityId` : l'activité est gardée (Q-1b-1).
    let mut maj = corps_tdfn("ACT");
    maj["label"] = json!("Vente renommée");
    maj["version"] = json!(0);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["label"], "Vente renommée");
    assert_eq!(activite_du_code(&pool, id).await, Some(a), "gardée");

    // `PUT` avec `activityId: null` : `ActivityRequired`, rien n'est retiré.
    let mut maj = corps_tdfn("ACT");
    maj["activityId"] = Value::Null;
    maj["version"] = json!(1);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_refus(st, &r, "activityId");
    assert_eq!(activite_du_code(&pool, id).await, Some(a));

    // `PUT` qui change d'activité (code non employé) : `200`, changée en base.
    let mut maj = corps_tdfn("ACT");
    maj["activityId"] = json!(b);
    maj["version"] = json!(1);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["activityId"], b);
    assert_eq!(activite_du_code(&pool, id).await, Some(b));
    let snap: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'vat_code.updated' AND entity_id = ? \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(snap["before"]["activity_id"], a, "{snap}");
    assert_eq!(snap["after"]["activity_id"], b, "{snap}");

    // `PUT` qui retire l'activité **et** rend le code effectif : admis (le code
    // n'est plus une vente TDFN).
    let mut maj = code_body("ACT", "sale", None, Some("normal"));
    maj["activityId"] = Value::Null;
    maj["version"] = json!(2);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    assert!(r["activityId"].is_null(), "{r}");
    assert_eq!(activite_du_code(&pool, id).await, None);
}

/// Story 86-1b (AC-3) — l'activité se lit avec la société, active (sauf si le
/// code la porte déjà), sur un code employé elle ne change pas (`409
/// VAT_CODE_IN_USE`), et la désactivation seule d'un code d'activité reste
/// admise.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_activite_d_un_code_inactive_introuvable_employe(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let a = activite_sql(&pool, s.id, "12345", true).await;
    let inactive = activite_sql(&pool, s.id, "34567", false).await;

    // Introuvable : `400` `activityId`.
    let mut x = corps_tdfn("INTR");
    x["activityId"] = json!(999_999);
    let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, x).await;
    assert_refus(st, &r, "activityId");
    assert!(erreur(&r).1.contains("introuvable"), "{r}");
    // Inactive, sur un code neuf : `400` `activityId`.
    let mut x = corps_tdfn("INACT");
    x["activityId"] = json!(inactive);
    let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, x).await;
    assert_refus(st, &r, "activityId");
    assert!(erreur(&r).1.contains("inactive"), "{r}");

    // Un code qui porte déjà l'activité, devenue inactive : son `PUT` de libellé
    // reste admis ; un code qui ne la portait pas ne la reçoit pas.
    let porte = vente_sql(
        &pool,
        s.id,
        "PORTE",
        (false, true, false),
        "CH",
        Some(inactive),
    )
    .await;
    let mut maj = corps_tdfn("PORTE");
    maj["activityId"] = json!(inactive);
    maj["label"] = json!("Renommé");
    maj["version"] = json!(0);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{porte}"), &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    let autre = vente_sql(&pool, s.id, "AUTRE", (false, true, false), "CH", Some(a)).await;
    let mut maj = corps_tdfn("AUTRE");
    maj["activityId"] = json!(inactive);
    maj["version"] = json!(0);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{autre}"), &s.jwt, maj).await;
    assert_refus(st, &r, "activityId");

    // Code d'activité **employé** : le libellé change, l'activité non (`409`).
    employer(&pool, s.id, autre).await;
    let mut maj = corps_tdfn("AUTRE");
    maj["label"] = json!("Employé renommé");
    maj["version"] = json!(0);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{autre}"), &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    let b = activite_sql(&pool, s.id, "45678", true).await;
    let mut maj = corps_tdfn("AUTRE");
    maj["label"] = json!("Employé renommé");
    maj["activityId"] = json!(b);
    maj["version"] = json!(1);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{autre}"), &s.jwt, maj).await;
    assert_eq!((st, erreur(&r).0), (409, "VAT_CODE_IN_USE"), "{r}");
    assert!(erreur(&r).1.contains("ni d'activité"), "{r}");
    assert_eq!(activite_du_code(&pool, autre).await, Some(a));

    // Désactivation seule d'un code d'activité : admise.
    let mut maj = corps_tdfn("AUTRE");
    maj["label"] = json!("Employé renommé");
    maj["active"] = json!(false);
    maj["version"] = json!(1);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{autre}"), &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["active"], false);
    assert_eq!(r["activityId"], a);
}

/// Story 86-1b (AC-3, C-1-11, C-1-16) — la tolérance de l'existant : un code
/// suisse déjà vente TDFN sans activité (posé en SQL, le `POST` le refuse
/// désormais) reste modifiable tant que le `PUT` n'élargit pas ses méthodes ; la
/// règle ne vaut pas pour un code d'une autre juridiction.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn tolerance_de_l_existant_sans_activite(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let a = activite_sql(&pool, s.id, "12345", true).await;
    let id = vente_sql(&pool, s.id, "ANC", (false, true, false), "CH", None).await;
    let chemin = format!("/api/v1/vat-codes/{id}");

    // Libellé modifié : `200`.
    let mut maj = corps_tdfn("ANC");
    maj["label"] = json!("Ancien renommé");
    maj["version"] = json!(0);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    // `flat_rate` ajoutée : `400` `activityId`.
    let mut maj = corps_tdfn("ANC");
    maj["methods"] = json!(["net_tax_rate", "flat_rate"]);
    maj["version"] = json!(1);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_refus(st, &r, "activityId");
    // `activityId` et un chiffre posés : `ActivityNotTaxableSale` (champ
    // `activityId`), jamais toléré.
    let mut maj = corps_tdfn("ANC");
    maj["formBox"] = json!(205);
    maj["activityId"] = json!(a);
    maj["version"] = json!(1);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_refus(st, &r, "activityId");
    assert!(erreur(&r).1.contains("sans chiffre"), "{r}");
    // `activityId` posé (activité active de la société) : `200`.
    let mut maj = corps_tdfn("ANC");
    maj["activityId"] = json!(a);
    maj["version"] = json!(1);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(activite_du_code(&pool, id).await, Some(a));

    // Le même cas, **employé** : libellé `200`, `activityId` posé `409`.
    let emp = vente_sql(&pool, s.id, "ANCEMP", (false, true, false), "CH", None).await;
    employer(&pool, s.id, emp).await;
    let chemin = format!("/api/v1/vat-codes/{emp}");
    let mut maj = corps_tdfn("ANCEMP");
    maj["label"] = json!("Employé renommé");
    maj["version"] = json!(0);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    let mut maj = corps_tdfn("ANCEMP");
    maj["activityId"] = json!(a);
    maj["version"] = json!(1);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_eq!((st, erreur(&r).0), (409, "VAT_CODE_IN_USE"), "{r}");

    // Un code `{effective, net_tax_rate}` qui reçoit `activityId` : `400`
    // `methods` (`ActivityMethods`).
    let mixte = vente_sql(&pool, s.id, "MIXTE", (true, true, false), "CH", None).await;
    let mut maj = corps_tdfn("MIXTE");
    maj["methods"] = json!(["effective", "net_tax_rate"]);
    maj["activityId"] = json!(a);
    maj["version"] = json!(0);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{mixte}"), &s.jwt, maj).await;
    assert_refus(st, &r, "methods");

    // Un code `DE` `{effective}` : un `PUT` qui lui ajoute `net_tax_rate` n'est
    // jamais refusé `activityId` (C-1-16) ; une activité y est refusée
    // (`ActivityNotSwiss`).
    sqlx::query(
        "INSERT INTO vat_rates (company_id, jurisdiction, category, label, rate, valid_from) \
         VALUES (?, 'DE', 'normal', 'Normal DE', 19.00, '2020-01-01')",
    )
    .bind(s.id)
    .execute(&pool)
    .await
    .unwrap();
    let de = vente_sql(&pool, s.id, "DEEFF", (true, false, false), "DE", None).await;
    let chemin = format!("/api/v1/vat-codes/{de}");
    let mut maj = corps_tdfn("DEEFF");
    maj["methods"] = json!(["effective", "net_tax_rate"]);
    maj["version"] = json!(0);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    let mut maj = corps_tdfn("DEEFF");
    maj["activityId"] = json!(a);
    maj["version"] = json!(1);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_refus(st, &r, "activityId");
    assert!(erreur(&r).1.contains("décompte suisse"), "{r}");

    // Revue de code P1 (L1) — un code `DE` qui **porte déjà** une activité (posée
    // hors de l'API) : son `PUT` de libellé et sa désactivation seule restent
    // admis ; seule une activité neuve est refusée `ActivityNotSwiss`.
    let de_act = vente_sql(&pool, s.id, "DEACT", (false, true, false), "DE", Some(a)).await;
    let chemin = format!("/api/v1/vat-codes/{de_act}");
    let mut maj = corps_tdfn("DEACT");
    maj["label"] = json!("DE renommé");
    maj["version"] = json!(0);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    let mut maj = corps_tdfn("DEACT");
    maj["label"] = json!("DE renommé");
    maj["active"] = json!(false);
    maj["version"] = json!(1);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["active"], false);
    assert_eq!(r["activityId"], a);
    let b = activite_sql(&pool, s.id, "56789", true).await;
    let mut maj = corps_tdfn("DEACT");
    maj["label"] = json!("DE renommé");
    maj["active"] = json!(false);
    maj["activityId"] = json!(b);
    maj["version"] = json!(2);
    let (st, r) = put(&app, &chemin, &s.jwt, maj).await;
    assert_refus(st, &r, "activityId");
    assert!(erreur(&r).1.contains("décompte suisse"), "{r}");
}

/// Deux sociétés A et B, chacune avec une activité de numéro `12345`, et un code
/// d'activité de B (`B1`) ; rend `(app, A, B, activité de A, activité de B, code
/// de B, entrées d'audit avant)`.
async fn deux_societes_et_leurs_activites(
    pool: &MySqlPool,
) -> (TestApp, Societe, Societe, i64, i64, i64, i64) {
    let (app, a) = montage(pool).await;
    let b = societe(pool, "Beta SA", "admin-b").await;
    let act_a = activite_sql(pool, a.id, "12345", true).await;
    let act_b = activite_sql(pool, b.id, "12345", true).await;
    let code_b = vente_sql(pool, b.id, "B1", (false, true, false), "CH", Some(act_b)).await;
    let audit_avant: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(pool)
        .await
        .unwrap();
    (app, a, b, act_a, act_b, code_b, audit_avant)
}

/// Story 86-1b (AC-3, AC-9-bis) — un code ne porte jamais l'activité d'une autre
/// société : le `POST` de B avec l'activité de A → `400` `activityId`, rien
/// d'écrit chez B, aucune entrée d'audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_activite_d_une_autre_societe_est_introuvable(pool: MySqlPool) {
    let (app, _a, b, act_a, _act_b, _code_b, audit_avant) =
        deux_societes_et_leurs_activites(&pool).await;

    let mut x = corps_tdfn("B2");
    x["activityId"] = json!(act_a);
    let (st, r) = post(&app, "/api/v1/vat-codes", &b.jwt, x).await;
    assert_refus(st, &r, "activityId");
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_codes WHERE company_id = ?")
        .bind(b.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 1, "aucun code écrit chez B");
    let audit_apres: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(audit_apres, audit_avant, "aucune entrée d'audit");
}

/// Revue de code P2 de la Story 86-1b (L5) — une équivalence neuve vers un code
/// d'un autre genre (achat) ou d'une autre juridiction (`DE`) est refusée en `400`
/// nommant l'équivalence ; vers une vente suisse, admise ; une équivalence déjà
/// portée (posée en SQL) se garde au `PUT`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_equivalence_relie_deux_codes_de_meme_genre_et_juridiction(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let mut achat = code_body("ACHAT", "purchase", Some(400), Some("normal"));
    achat["methods"] = json!(["net_tax_rate"]);
    let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, achat).await;
    assert_eq!(st, 201, "{r}");
    let achat_id = r["id"].as_i64().unwrap();
    let de_id = vente_sql(&pool, s.id, "DEV", (false, true, false), "DE", None).await;
    let mut export = code_body("EXP", "sale", Some(220), None);
    export["methods"] = json!(["effective", "net_tax_rate"]);
    let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, export).await;
    assert_eq!(st, 201, "{r}");
    let export_id = r["id"].as_i64().unwrap();
    let avec = |code: &str, cible: i64| {
        let mut b = code_body(code, "sale", None, Some("normal"));
        b["equivalences"] = json!([{ "method": "net_tax_rate", "equivalentCodeId": cible }]);
        b
    };

    // Genre différent : refusé.
    let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, avec("S1", achat_id)).await;
    assert_refus(st, &r, "equivalences[0]");
    assert!(erreur(&r).1.contains("genre"), "{r}");
    // Juridiction différente : refusée.
    let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, avec("S2", de_id)).await;
    assert_refus(st, &r, "equivalences[0]");
    assert!(erreur(&r).1.contains("juridiction"), "{r}");
    // Vente suisse : admise.
    let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, avec("S3", export_id)).await;
    assert_eq!(st, 201, "{r}");
    let s3 = r["id"].as_i64().unwrap();
    // Au `PUT` aussi : remplacer la cible par l'achat est refusé.
    let mut maj = avec("S3", achat_id);
    maj["version"] = json!(0);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{s3}"), &s.jwt, maj).await;
    assert_refus(st, &r, "equivalences[0]");
    // Une équivalence déjà portée vers un achat (posée hors de l'API) se garde.
    sqlx::query("UPDATE vat_code_equivalences SET equivalent_code_id = ? WHERE code_id = ?")
        .bind(achat_id)
        .bind(s3)
        .execute(&pool)
        .await
        .unwrap();
    let mut maj = avec("S3", achat_id);
    maj["label"] = json!("Renommé");
    maj["version"] = json!(0);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{s3}"), &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    // Revue de code P3 : une équivalence déjà portée se rejuge quand le genre du
    // code change. Une vente équivalente à une vente (`EXP`) qui devient un achat
    // en gardant son équivalence est refusée.
    let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, avec("S4", export_id)).await;
    assert_eq!(st, 201, "{r}");
    let s4 = r["id"].as_i64().unwrap();
    let mut achat_s4 = code_body("S4", "purchase", Some(400), Some("normal"));
    achat_s4["equivalences"] = json!([{ "method": "net_tax_rate", "equivalentCodeId": export_id }]);
    achat_s4["version"] = json!(0);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{s4}"), &s.jwt, achat_s4).await;
    assert_refus(st, &r, "equivalences[0]");
    assert!(erreur(&r).1.contains("genre"), "{r}");
}

/// Story 86-1b (AC-3, AC-9-bis ; revue de code P1, L3) — le même refus au `PUT`,
/// dans un test à part pour que la mutation « lecture de l'activité sans la
/// société » soit tuée aussi par ce chemin : le `PUT` de `B1` avec l'activité de A
/// → `400` `activityId`, version et activité inchangées, aucune entrée d'audit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_activite_d_une_autre_societe_est_introuvable_au_put(pool: MySqlPool) {
    let (app, _a, b, act_a, act_b, code_b, audit_avant) =
        deux_societes_et_leurs_activites(&pool).await;
    let mut maj = corps_tdfn("B1");
    maj["activityId"] = json!(act_a);
    maj["version"] = json!(0);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{code_b}"), &b.jwt, maj).await;
    assert_refus(st, &r, "activityId");
    assert_eq!(version_du_code(&pool, code_b).await, 0);
    assert_eq!(activite_du_code(&pool, code_b).await, Some(act_b));
    let audit_apres: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(audit_apres, audit_avant, "aucune entrée d'audit");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_refus_nomment_le_champ(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let cas = [
        (code_body("X1", "vente", None, None), "kind"),
        (
            json!({ "code": "X2", "label": "L", "kind": "sale", "rateCategory": "normal",
                    "methods": ["tdfn"] }),
            "methods[0]",
        ),
        (
            json!({ "code": "X3", "label": "L", "kind": "purchase", "formBox": 400,
                    "rateCategory": "normal", "methods": ["effective"],
                    "deductiblePct": "beaucoup" }),
            "deductiblePct",
        ),
        (
            json!({ "code": "X4", "label": "L", "kind": "sale", "rateCategory": "normal",
                    "methods": [] }),
            "methods",
        ),
        (
            code_body("X5", "sale", None, Some("inconnue")),
            "rateCategory",
        ),
        (code_body("X6", "outside", Some(220), None), "formBox"),
        (code_body("  ", "sale", None, Some("normal")), "code"),
    ];
    for (body, champ) in cas {
        let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, body).await;
        assert_eq!(st, 400, "{champ} : {r}");
        let (code, msg) = erreur(&r);
        assert_eq!(code, "VALIDATION_ERROR", "{champ}");
        assert!(msg.starts_with(champ), "{champ} attendu, reçu « {msg} »");
    }
    // Corps illisible : 400 JSON, et non le 422 texte d'Axum.
    let resp = app
        .client
        .post(app.url("/api/v1/vat-codes"))
        .header("Authorization", format!("Bearer {}", s.jwt))
        .header("Content-Type", "application/json")
        .body("{pas du json")
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(erreur(&body).0, "VALIDATION_ERROR");
    assert_eq!(compter_audit(&pool, "vat_code.created").await, 0);
}

/// Revue de code P1, H-1 (#394, AC-16) : la base compare les catégories sans
/// casse ni accent ; la catégorie `exempt` est refusée sous toutes ses
/// graphies, et toute catégorie s'enregistre dans la graphie des taux.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_categorie_se_compare_comme_en_base(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    for (i, variante) in ["Exempt", "EXEMPT", " eXeMpT ", "exémpt"]
        .iter()
        .enumerate()
    {
        let (st, r) = post(
            &app,
            "/api/v1/vat-codes",
            &s.jwt,
            code_body(&format!("E{i}"), "sale", None, Some(variante)),
        )
        .await;
        assert_eq!(st, 400, "{variante} : {r}");
        let (code, msg) = erreur(&r);
        assert_eq!(code, "VALIDATION_ERROR", "{variante}");
        assert!(msg.starts_with("rateCategory"), "{variante} : « {msg} »");
    }
    assert_eq!(compter_audit(&pool, "vat_code.created").await, 0);

    let (st, c) = post(
        &app,
        "/api/v1/vat-codes",
        &s.jwt,
        code_body("N1", "sale", None, Some("NORMAL")),
    )
    .await;
    assert_eq!(st, 201, "{c}");
    assert_eq!(c["rateCategory"], "normal");
    let id = c["id"].as_i64().unwrap();
    let en_base: String = sqlx::query_scalar("SELECT rate_category FROM vat_codes WHERE id = ?")
        .bind(id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(en_base, "normal");

    // `PUT` : même règle ; « Normal » ne change pas le sens du code.
    let mut maj = code_body("N1", "sale", None, Some("Normal"));
    maj["version"] = json!(0);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{id}"), &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["rateCategory"], "normal");
    let mut exempt = code_body("N1", "sale", None, Some("Exempt"));
    exempt["version"] = json!(1);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{id}"), &s.jwt, exempt).await;
    assert_eq!(st, 400, "{r}");
    assert!(erreur(&r).1.starts_with("rateCategory"), "{r}");
}

/// Revue de code P1, L-3 : `?includeInactive=` mal formé rend le 400 JSON.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn include_inactive_mal_forme_rend_un_400_json(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let (st, r) = get(&app, "/api/v1/vat-codes?includeInactive=abc", &s.jwt).await;
    assert_eq!(st, 400, "{r}");
    let (code, msg) = erreur(&r);
    assert_eq!(code, "VALIDATION_ERROR");
    assert_eq!(
        msg, "includeInactive : « abc » n'est pas un booléen (true ou false)",
        "« {msg} »"
    );
    for ok in ["true", "false"] {
        let (st, _) = get(
            &app,
            &format!("/api/v1/vat-codes?includeInactive={ok}"),
            &s.jwt,
        )
        .await;
        assert_eq!(st, 200, "{ok}");
    }
}

/// Revue de code P2, L-1 : une clé répétée rend aussi le 400 JSON qui nomme le
/// paramètre (Axum la rejetait en texte avant le handler).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn include_inactive_repete_rend_un_400_json(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    for q in [
        "includeInactive=true&includeInactive=false",
        "includeInactive=true&includeInactive=true",
    ] {
        let (st, r) = get(&app, &format!("/api/v1/vat-codes?{q}"), &s.jwt).await;
        assert_eq!(st, 400, "{q} : {r}");
        let (code, msg) = erreur(&r);
        assert_eq!(code, "VALIDATION_ERROR", "{r}");
        assert_eq!(msg, "paramètre « includeInactive » répété", "« {msg} »");
    }
}

/// Même patron sur `GET /vat-rates` : `?date=` répétée ou mal formée, `history=`
/// mal formé, rendent le 400 JSON et non le texte d'Axum.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn vat_rates_requete_mal_formee_rend_un_400_json(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    // Phrase française fixe, sans texte de serde (revue de code P3, L-1 et L-3).
    for (q, attendu) in [
        (
            "date=2024-01-01&date=2024-02-01",
            "paramètre « date » répété",
        ),
        ("date=pas-une-date", "paramètre « date » invalide"),
        ("history=true&history=false", "paramètre « history » répété"),
        ("history=oui", "paramètre « history » invalide"),
    ] {
        let (st, r) = get(&app, &format!("/api/v1/vat-rates?{q}"), &s.jwt).await;
        assert_eq!(st, 400, "{q} : {r}");
        let (code, msg) = erreur(&r);
        assert_eq!(code, "VALIDATION_ERROR", "{q} : {r}");
        assert_eq!(msg, attendu, "{q} : « {msg} »");
    }
}

// ---------------------------------------------------------------------------
// Équivalences et codes employés
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn equivalences_et_codes_employes(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let mut cible = code_body("CIBLE", "sale", Some(220), None);
    cible["methods"] = json!(["effective", "net_tax_rate", "flat_rate"]);
    let (st, c) = post(&app, "/api/v1/vat-codes", &s.jwt, cible.clone()).await;
    assert_eq!(st, 201, "{c}");
    let cible_id = c["id"].as_i64().unwrap();
    let (_, eff) = post(
        &app,
        "/api/v1/vat-codes",
        &s.jwt,
        code_body("EFF", "sale", Some(230), None),
    )
    .await;
    let eff_id = eff["id"].as_i64().unwrap();

    // Refus : méthode où le code est déjà valide ; cible non valide pour la
    // méthode ; cible introuvable ; deux fois la même méthode.
    let mut src = code_body("SRC", "sale", None, Some("normal"));
    for (eqs, entree) in [
        (
            json!([{ "method": "effective", "equivalentCodeId": cible_id }]),
            "equivalences[0]",
        ),
        (
            json!([{ "method": "net_tax_rate", "equivalentCodeId": eff_id }]),
            "equivalences[0]",
        ),
        (
            json!([{ "method": "net_tax_rate", "equivalentCodeId": 999_999 }]),
            "equivalences[0]",
        ),
        (
            json!([{ "method": "flat_rate", "equivalentCodeId": cible_id },
                   { "method": "flat_rate", "equivalentCodeId": cible_id }]),
            "equivalences[1]",
        ),
    ] {
        src["equivalences"] = eqs;
        let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, src.clone()).await;
        assert_eq!(st, 400, "{r}");
        assert!(erreur(&r).1.starts_with(entree), "{r}");
    }

    src["equivalences"] = json!([{ "method": "net_tax_rate", "equivalentCodeId": cible_id }]);
    let (st, created) = post(&app, "/api/v1/vat-codes", &s.jwt, src.clone()).await;
    assert_eq!(st, 201, "{created}");
    let src_id = created["id"].as_i64().unwrap();
    assert_eq!(
        created["equivalences"],
        json!([{ "method": "net_tax_rate", "equivalentCodeId": cible_id }])
    );

    // Équivalence vers soi-même : refusée.
    let mut vers_soi = src.clone();
    vers_soi["equivalences"] = json!([{ "method": "flat_rate", "equivalentCodeId": src_id }]);
    vers_soi["version"] = json!(0);
    let (st, r) = put(
        &app,
        &format!("/api/v1/vat-codes/{src_id}"),
        &s.jwt,
        vers_soi,
    )
    .await;
    assert_eq!(st, 400, "{r}");

    // La cible est employée.
    let (_, list) = get(&app, "/api/v1/vat-codes", &s.jwt).await;
    let l = list.as_array().unwrap();
    let vue = |id: i64| l.iter().find(|c| c["id"] == id).unwrap().clone();
    assert_eq!(vue(cible_id)["inUse"], true);
    assert_eq!(vue(src_id)["inUse"], false);
    let (st, r) = delete(
        &app,
        &format!("/api/v1/vat-codes/{cible_id}"),
        &s.jwt,
        Some(json!({ "version": 0 })),
    )
    .await;
    assert_eq!(st, 409);
    assert_eq!(erreur(&r).0, "VAT_CODE_IN_USE");
    let mut autre = cible.clone();
    autre["formBox"] = json!(230);
    autre["version"] = json!(0);
    let (st, r) = put(
        &app,
        &format!("/api/v1/vat-codes/{cible_id}"),
        &s.jwt,
        autre,
    )
    .await;
    assert_eq!(st, 409);
    assert_eq!(erreur(&r).0, "VAT_CODE_IN_USE");
    // Libellé, désactivation : admis ; l'équivalence reste.
    let mut desactive = cible.clone();
    desactive["label"] = json!("Exportations");
    desactive["active"] = json!(false);
    desactive["version"] = json!(0);
    let (st, r) = put(
        &app,
        &format!("/api/v1/vat-codes/{cible_id}"),
        &s.jwt,
        desactive,
    )
    .await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["active"], false);
    let (_, list) = get(&app, "/api/v1/vat-codes", &s.jwt).await;
    assert!(list.as_array().unwrap().iter().all(|c| c["id"] != cible_id));
    let (_, list) = get(&app, "/api/v1/vat-codes?includeInactive=true", &s.jwt).await;
    let srcv = list
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == src_id)
        .unwrap()
        .clone();
    assert_eq!(srcv["equivalences"].as_array().unwrap().len(), 1);
    // Une cible inactive ne se choisit plus.
    let mut neuf = code_body("SRC2", "sale", None, Some("normal"));
    neuf["equivalences"] = json!([{ "method": "flat_rate", "equivalentCodeId": cible_id }]);
    let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, neuf).await;
    assert_eq!(st, 400, "{r}");
    // Revue de code P1, M-1 : la source, qui garde son équivalence inchangée
    // vers la cible désactivée, se modifie encore ; une équivalence NEUVE vers
    // la cible inactive est refusée.
    let mut libelle = src.clone();
    libelle["label"] = json!("Ventes, libellé neuf");
    libelle["version"] = json!(0);
    let (st, r) = put(
        &app,
        &format!("/api/v1/vat-codes/{src_id}"),
        &s.jwt,
        libelle.clone(),
    )
    .await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["label"], "Ventes, libellé neuf");
    assert_eq!(
        r["equivalences"],
        json!([{ "method": "net_tax_rate", "equivalentCodeId": cible_id }])
    );
    let mut ajout = libelle.clone();
    ajout["version"] = json!(1);
    ajout["equivalences"] = json!([
        { "method": "net_tax_rate", "equivalentCodeId": cible_id },
        { "method": "flat_rate", "equivalentCodeId": cible_id },
    ]);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{src_id}"), &s.jwt, ajout).await;
    assert_eq!(st, 400, "{r}");
    assert!(erreur(&r).1.starts_with("equivalences[1]"), "{r}");
    // Supprimer la source libère la cible.
    let (st, _) = delete(
        &app,
        &format!("/api/v1/vat-codes/{src_id}"),
        &s.jwt,
        Some(json!({ "version": 1 })),
    )
    .await;
    assert_eq!(st, 204);
    let (st, _) = delete(
        &app,
        &format!("/api/v1/vat-codes/{cible_id}"),
        &s.jwt,
        Some(json!({ "version": 1 })),
    )
    .await;
    assert_eq!(st, 204);
}

// ---------------------------------------------------------------------------
// RBAC, clés d'API, onboarding, deux sociétés
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn roles_cles_d_api_et_onboarding(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let comptable = create_user(&pool, "compta", Role::Comptable, s.id).await;
    let jwt_c = forge_jwt(comptable, "Comptable", s.id);
    let (st, _) = get(&app, "/api/v1/vat-codes", &jwt_c).await;
    assert_eq!(st, 200);
    let (st, _) = post(
        &app,
        "/api/v1/vat-codes",
        &jwt_c,
        code_body("C1", "sale", None, Some("normal")),
    )
    .await;
    assert_eq!(st, 403);

    // Revue de code P1, L-4 : le Comptable est refusé sur les quatre
    // mutations, et un code existant n'en est pas touché.
    let (st, c) = post(
        &app,
        "/api/v1/vat-codes",
        &s.jwt,
        code_body("A1", "sale", None, Some("normal")),
    )
    .await;
    assert_eq!(st, 201, "{c}");
    let id = c["id"].as_i64().unwrap();
    let mut maj = code_body("A1", "sale", None, Some("normal"));
    maj["label"] = json!("Changé par le Comptable");
    maj["version"] = json!(0);
    let (st, _) = put(&app, &format!("/api/v1/vat-codes/{id}"), &jwt_c, maj).await;
    assert_eq!(st, 403);
    let (st, _) = delete(
        &app,
        &format!("/api/v1/vat-codes/{id}"),
        &jwt_c,
        Some(json!({ "version": 0 })),
    )
    .await;
    assert_eq!(st, 403);
    let (st, _) = post(&app, "/api/v1/vat-codes/swiss-set", &jwt_c, json!({})).await;
    assert_eq!(st, 403);
    let (label, version): (String, i32) =
        sqlx::query_as("SELECT label, version FROM vat_codes WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((label.as_str(), version), ("Libellé A1", 0));
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_codes")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 1, "le jeu suisse ne s'est pas installé");

    let (_, key) =
        common::create_key_via_http(&app.client, &app.base_url, &s.jwt, "k", "read-write").await;
    let (st, _) = get(&app, "/api/v1/vat-codes", &key).await;
    assert_eq!(st, 200);
    let (st, r) = post(&app, "/api/v1/vat-codes/swiss-set", &key, json!({})).await;
    assert_eq!(st, 403);
    assert_eq!(erreur(&r).0, "API_KEY_ADMIN_FORBIDDEN");
    // Une clé `read` lit les codes.
    let (_, ro) =
        common::create_key_via_http(&app.client, &app.base_url, &s.jwt, "ro", "read").await;
    let (st, l) = get(&app, "/api/v1/vat-codes", &ro).await;
    assert_eq!(st, 200, "{l}");
    assert_eq!(l.as_array().unwrap().len(), 1);

    // Onboarding inachevé : mutations refusées, en `412 ONBOARDING_NOT_COMPLETE`.
    sqlx::query("UPDATE onboarding_state SET step_completed = 3, is_demo = FALSE")
        .execute(&pool)
        .await
        .unwrap();
    let (st, r) = post(&app, "/api/v1/vat-codes/swiss-set", &s.jwt, json!({})).await;
    assert_eq!(st, 412, "{r}");
    assert_eq!(erreur(&r).0, "ONBOARDING_NOT_COMPLETE");
    let n: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_codes")
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n, 1);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deux_societes_ne_se_voient_pas(pool: MySqlPool) {
    let (app, a) = montage(&pool).await;
    let b = societe(&pool, "Beta SA", "admin-b").await;
    let (st, c) = post(
        &app,
        "/api/v1/vat-codes",
        &a.jwt,
        code_body("VA", "sale", None, Some("normal")),
    )
    .await;
    assert_eq!(st, 201);
    let id_a = c["id"].as_i64().unwrap();
    let audit_avant = common::audit_count(&pool).await;

    let mut maj = code_body("VB", "sale", None, Some("normal"));
    maj["version"] = json!(0);
    let (st, _) = put(&app, &format!("/api/v1/vat-codes/{id_a}"), &b.jwt, maj).await;
    assert_eq!(st, 404);
    let (st, _) = delete(
        &app,
        &format!("/api/v1/vat-codes/{id_a}"),
        &b.jwt,
        Some(json!({ "version": 0 })),
    )
    .await;
    assert_eq!(st, 404);
    assert_eq!(common::audit_count(&pool).await, audit_avant);

    // Équivalence vers le code de l'autre société : 400.
    let mut x = code_body("XB", "sale", None, Some("normal"));
    x["equivalences"] = json!([{ "method": "flat_rate", "equivalentCodeId": id_a }]);
    let (st, _) = post(&app, "/api/v1/vat-codes", &b.jwt, x).await;
    assert_eq!(st, 400);

    // Le jeu de B ne s'installe que chez B ; un code « va » chez B n'est pas un
    // doublon du « VA » de A.
    let (st, _) = post(&app, "/api/v1/vat-codes/swiss-set", &b.jwt, json!({})).await;
    assert_eq!(st, 200);
    let n_a: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM vat_codes WHERE company_id = ?")
        .bind(a.id)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(n_a, 1);
    let (st, _) = post(
        &app,
        "/api/v1/vat-codes",
        &b.jwt,
        code_body("va", "sale", None, Some("normal")),
    )
    .await;
    assert_eq!(st, 201);
    let (_, list_a) = get(&app, "/api/v1/vat-codes", &a.jwt).await;
    assert_eq!(list_a.as_array().unwrap().len(), 1);
    let (_, list_b) = get(&app, "/api/v1/vat-codes", &b.jwt).await;
    // Le jeu (31 codes depuis la Story 85-6b1) et le code `va`.
    assert_eq!(list_b.as_array().unwrap().len(), 32);
    assert!(list_b.as_array().unwrap().iter().all(|c| c["id"] != id_a));
}

// ---------------------------------------------------------------------------
// Story 81-1c — chiffre et taux à la date, juridiction, exception du `PUT`
// ---------------------------------------------------------------------------

/// AC-12 — `GET /vat-codes?date=` : `atDate` porte le taux de la catégorie dans
/// la juridiction du code et le chiffre à la date (fixe ou déduit).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_chiffre_et_le_taux_a_la_date(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let (st, _) = post(&app, "/api/v1/vat-codes/swiss-set", &s.jwt, json!({})).await;
    assert_eq!(st, 200);
    let a_la = |date: &'static str| {
        let app = &app;
        let jwt = s.jwt.clone();
        async move {
            let (st, v) = get(app, &format!("/api/v1/vat-codes?date={date}"), &jwt).await;
            assert_eq!(st, 200, "{v}");
            v.as_array().unwrap().clone()
        }
    };
    let trouve = |l: &[Value], code: &str| l.iter().find(|c| c["code"] == code).unwrap().clone();
    // Story 83-4a : une acquisition retrouvée par genre, chiffre de déduction et
    // catégorie ; son `atDate.formBox` est le chiffre de la dette (38x).
    let acquisition = |l: &[Value], deduction: i64, cat: &str| {
        l.iter()
            .find(|c| {
                c["kind"] == "acquisition" && c["formBox"] == deduction && c["rateCategory"] == cat
            })
            .unwrap()
            .clone()
    };

    let l = a_la("2023-06-30").await;
    let tva = trouve(&l, "TVA");
    assert_eq!(tva["atDate"]["date"], "2023-06-30");
    assert_eq!(tva["atDate"]["rate"], "7.70");
    assert_eq!(tva["atDate"]["formBox"], 302);
    assert!(tva["formBox"].is_null(), "le chiffre posé reste vide");
    for (deduction, cat) in [(400, "normal"), (405, "reduced")] {
        assert_eq!(acquisition(&l, deduction, cat)["atDate"]["formBox"], 382);
    }
    let export = trouve(&l, "EXPORT");
    assert!(export["atDate"]["rate"].is_null());
    assert_eq!(export["atDate"]["formBox"], 220);

    let l = a_la("2024-01-01").await;
    let tva = trouve(&l, "TVA");
    assert_eq!(tva["atDate"]["rate"], "8.10");
    assert_eq!(tva["atDate"]["formBox"], 303);
    for (deduction, cat) in [
        (400, "normal"),
        (400, "reduced"),
        (405, "normal"),
        (405, "reduced"),
    ] {
        let a = acquisition(&l, deduction, cat);
        assert_eq!(a["atDate"]["formBox"], 383);
        assert_eq!(
            a["formBox"], deduction,
            "le chiffre posé reste celui de la déduction"
        );
    }
    assert_eq!(trouve(&l, "IPI")["atDate"]["formBox"], 405);

    // Refus : date invalide ou hors bornes.
    for q in ["date=2023-13-01", "date=hier", "date=0999-12-31"] {
        let (st, r) = get(&app, &format!("/api/v1/vat-codes?{q}"), &s.jwt).await;
        assert_eq!(st, 400, "{q} : {r}");
        assert_eq!(erreur(&r).0, "VALIDATION_ERROR", "{q}");
        assert!(erreur(&r).1.contains("date"), "{q} : {r}");
    }
    // Sans `date` : les clés d'avant plus `jurisdiction`.
    let (_, l) = get(&app, "/api/v1/vat-codes", &s.jwt).await;
    let mut cles: Vec<String> = l[0].as_object().unwrap().keys().cloned().collect();
    cles.sort();
    assert_eq!(
        cles,
        [
            "active",
            // Story 86-1b (AC-3) : l'activité, toujours rendue (`null` sans).
            "activityId",
            "code",
            "deductiblePct",
            "equivalences",
            "formBox",
            "id",
            "inUse",
            "jurisdiction",
            "kind",
            "label",
            "methods",
            "rateCategory",
            // Story 85-6b1 : l'attribut d'autoliquidation, toujours rendu.
            "reverseCharge",
            "version"
        ]
        .map(String::from)
    );
}

/// AC-12 — un code d'une autre juridiction (fixture) lit le taux de SA
/// juridiction ; AC-4 — il garde sa juridiction au `PUT`, et sa catégorie se
/// contrôle contre les taux de sa juridiction.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_code_etranger_garde_sa_juridiction(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    sqlx::query(
        "INSERT INTO vat_rates (company_id, jurisdiction, category, label, rate, valid_from) \
         VALUES (?, 'DE', 'normal', 'Normal DE', 19.00, '2020-01-01'), \
                (?, 'DE', 'standard', 'Standard DE', 7.00, '2020-01-01')",
    )
    .bind(s.id)
    .bind(s.id)
    .execute(&pool)
    .await
    .unwrap();
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, jurisdiction, code, label, kind, rate_category, \
         valid_effective, valid_net_tax_rate, valid_flat_rate) \
         VALUES (?, 'DE', 'DEVENTE', 'Vente DE', 'sale', 'normal', TRUE, TRUE, TRUE) RETURNING id",
    )
    .bind(s.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let (_, l) = get(&app, "/api/v1/vat-codes?date=2025-01-01", &s.jwt).await;
    let c = l
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == id)
        .unwrap()
        .clone();
    assert_eq!(c["jurisdiction"], "DE");
    assert_eq!(c["atDate"]["rate"], "19.00");

    // `PUT` qui change le libellé : la juridiction reste `DE` (le corps ne la
    // porte pas ; un champ `jurisdiction` envoyé n'est pas lu).
    let mut maj = code_body("DEVENTE", "sale", None, Some("normal"));
    maj["label"] = json!("Vente DE renommée");
    maj["methods"] = json!(["effective", "net_tax_rate", "flat_rate"]);
    maj["version"] = json!(0);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{id}"), &s.jwt, maj).await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["jurisdiction"], "DE");
    assert_eq!(r["label"], "Vente DE renommée");

    // Un code CH dont la catégorie n'existe qu'en DE est refusé (`rateCategory`).
    let (st, r) = post(
        &app,
        "/api/v1/vat-codes",
        &s.jwt,
        code_body("CHSTD", "sale", None, Some("standard")),
    )
    .await;
    assert_eq!(st, 400, "{r}");
    assert!(erreur(&r).1.starts_with("rateCategory"), "{r}");
}

/// AC-10 — un code hors des règles neuves (une acquisition à 383, posée par SQL)
/// se désactive par un `PUT` égal au code lu, `active` à `false` ; tout autre
/// `PUT` (libellé, réactivation) rend le refus de règle. L'ordre : forme (400),
/// lecture (404), version (409), règle (400). Un `POST` d'acquisition à 383 rend
/// `FormBoxNotAllowed` (Story 83-4a, AC-12 : 400 ou 405 seulement).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_desactivation_d_un_code_hors_des_regles(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, rate_category, \
         valid_effective) VALUES (?, 'ANCIEN', 'Ancien', 'acquisition', 383, 'normal', TRUE) \
         RETURNING id",
    )
    .bind(s.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let corps = |active: bool, version: i64| {
        json!({
            "code": "ANCIEN", "label": "Ancien", "kind": "acquisition", "formBox": 383,
            "rateCategory": "normal", "methods": ["effective"], "active": active,
            "version": version,
        })
    };
    let chemin = format!("/api/v1/vat-codes/{id}");

    // Le même `PUT` qui change aussi le libellé : refus de règle.
    let mut b = corps(false, 0);
    b["label"] = json!("Ancien renommé");
    let (st, r) = put(&app, &chemin, &s.jwt, b).await;
    assert_eq!((st, erreur(&r).0), (400, "VALIDATION_ERROR"), "{r}");
    assert!(erreur(&r).1.starts_with("formBox"), "{r}");

    // Désactivation : corps égal, `active` à `false` → 200, inactif.
    let (st, r) = put(&app, &chemin, &s.jwt, corps(false, 0)).await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["active"], false);
    assert_eq!(r["formBox"], 383);

    // Réactivation (seul `active` change) : refus de règle.
    let (st, r) = put(&app, &chemin, &s.jwt, corps(true, 1)).await;
    assert_eq!(st, 400, "{r}");
    assert!(erreur(&r).1.starts_with("formBox"), "{r}");

    // Ordre : règle sur un code absent → 404 ; sur une version périmée → 409 ;
    // forme sur un code absent → 400.
    let (st, _) = put(&app, "/api/v1/vat-codes/999999", &s.jwt, corps(true, 0)).await;
    assert_eq!(st, 404);
    let (st, r) = put(&app, &chemin, &s.jwt, corps(true, 0)).await;
    assert_eq!((st, erreur(&r).0), (409, "OPTIMISTIC_LOCK_CONFLICT"), "{r}");
    let mut forme = corps(true, 0);
    forme["kind"] = json!("inconnu");
    let (st, r) = put(&app, "/api/v1/vat-codes/999999", &s.jwt, forme).await;
    assert_eq!((st, erreur(&r).0), (400, "VALIDATION_ERROR"), "{r}");

    // `POST` d'une acquisition à 383 : `FormBoxNotAllowed`, champ `formBox`.
    let (st, r) = post(
        &app,
        "/api/v1/vat-codes",
        &s.jwt,
        code_body("NEUF", "acquisition", Some(383), Some("normal")),
    )
    .await;
    assert_eq!(st, 400, "{r}");
    assert!(
        erreur(&r).1.starts_with("formBox") && erreur(&r).1.contains("n'est pas admis"),
        "{r}"
    );
    // Story 83-4a (AC-12) : sans chiffre, `FormBoxRequired` ; à 405, admis.
    let (st, r) = post(
        &app,
        "/api/v1/vat-codes",
        &s.jwt,
        code_body("NEUF", "acquisition", None, Some("normal")),
    )
    .await;
    assert_eq!(st, 400, "{r}");
    assert!(erreur(&r).1.starts_with("formBox"), "{r}");
    let (st, r) = post(
        &app,
        "/api/v1/vat-codes",
        &s.jwt,
        code_body("NEUF", "acquisition", Some(405), Some("normal")),
    )
    .await;
    assert_eq!(st, 201, "{r}");
    assert_eq!(r["formBox"], 405);
}

/// Story 83-4a (AC-14) — `POST /vat-codes/swiss-set` sur une société qui porte
/// `APSETR` dans la forme de 81-1c (acquisition sans chiffre, posée par SQL) :
/// `codesRetired` le nomme, l'audit porte `codes_retired`, le code est inactif à
/// 400 (chiffre de déduction de son remplaçant).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_installation_rend_les_codes_retires(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, rate_category, valid_effective) \
         VALUES (?, 'APSETR', 'Ancien', 'acquisition', 'normal', TRUE) RETURNING id",
    )
    .bind(s.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let (st, r) = post(&app, "/api/v1/vat-codes/swiss-set", &s.jwt, json!({})).await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(r["codesRetired"], json!(["APSETR"]));
    let details: Value = sqlx::query_scalar(
        "SELECT details_json FROM audit_log WHERE action = 'vat_code.swiss_set_installed'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(details["codes_retired"], json!(["APSETR"]));
    let (active, form_box): (bool, Option<i16>) =
        sqlx::query_as("SELECT active, form_box FROM vat_codes WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((active, form_box), (false, Some(400)));
}

/// Story 81-6 (AC-1) — le chiffre 200, total des contre-prestations que le décompte
/// calcule, n'est le chiffre d'aucun code : un `POST` qui le porte, et un `PUT` qui y
/// porte un code existant, rendent `400 VALIDATION_ERROR` nommant `formBox`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_chiffre_200_est_refuse(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    for cat in [None, Some("normal")] {
        let (st, r) = post(
            &app,
            "/api/v1/vat-codes",
            &s.jwt,
            code_body("TOTAL", "sale", Some(200), cat),
        )
        .await;
        assert_eq!((st, erreur(&r).0), (400, "VALIDATION_ERROR"), "{r}");
        assert!(erreur(&r).1.starts_with("formBox"), "{r}");
    }
    let (st, c) = post(
        &app,
        "/api/v1/vat-codes",
        &s.jwt,
        code_body("EXPORT", "sale", Some(220), None),
    )
    .await;
    assert_eq!(st, 201, "{c}");
    let id = c["id"].as_i64().unwrap();
    let mut b = code_body("EXPORT", "sale", Some(200), None);
    b["version"] = json!(0);
    let (st, r) = put(&app, &format!("/api/v1/vat-codes/{id}"), &s.jwt, b).await;
    assert_eq!((st, erreur(&r).0), (400, "VALIDATION_ERROR"), "{r}");
    assert!(erreur(&r).1.starts_with("formBox"), "{r}");
    assert_eq!(compter_audit(&pool, "vat_code.created").await, 1);
    assert_eq!(compter_audit(&pool, "vat_code.updated").await, 0);
}

/// Story 81-6 (AC-4, C-6-1) — un code de chiffre 200 posé hors de l'écran (par SQL ici,
/// par l'API avant la Story 81-6) et **employé** (cible d'une équivalence, au sens de
/// `EMPLOIS`) reste lisible et se **désactive** (exception de désactivation de la Story
/// 81-1c) ; tout autre `PUT`, même du seul libellé, rend le refus de règle.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_code_200_employe_se_desactive(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO vat_codes (company_id, code, label, kind, form_box, rate_category, \
         valid_effective, valid_net_tax_rate) \
         VALUES (?, 'TOTAL', 'Total', 'sale', 200, NULL, TRUE, TRUE) RETURNING id",
    )
    .bind(s.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    // Une source dont l'équivalence TDFN désigne le code de 200 : il est employé.
    let mut src = code_body("SRC", "sale", None, Some("normal"));
    src["equivalences"] = json!([{ "method": "net_tax_rate", "equivalentCodeId": id }]);
    let (st, r) = post(&app, "/api/v1/vat-codes", &s.jwt, src).await;
    assert_eq!(st, 201, "{r}");
    let (_, list) = get(&app, "/api/v1/vat-codes", &s.jwt).await;
    let vu = list
        .as_array()
        .unwrap()
        .iter()
        .find(|c| c["id"] == id)
        .unwrap()
        .clone();
    assert_eq!(
        (vu["formBox"].clone(), vu["inUse"].clone()),
        (json!(200), json!(true))
    );

    let corps = |label: &str, active: bool, version: i64| {
        json!({
            "code": "TOTAL", "label": label, "kind": "sale", "formBox": 200,
            "rateCategory": null, "methods": ["effective", "net_tax_rate"],
            "active": active, "version": version,
        })
    };
    let chemin = format!("/api/v1/vat-codes/{id}");
    // Le libellé changé : refus de règle.
    let (st, r) = put(&app, &chemin, &s.jwt, corps("Total renommé", false, 0)).await;
    assert_eq!((st, erreur(&r).0), (400, "VALIDATION_ERROR"), "{r}");
    assert!(erreur(&r).1.starts_with("formBox"), "{r}");
    // Désactivation : corps égal au code lu, `active` à `false` → 200.
    let (st, r) = put(&app, &chemin, &s.jwt, corps("Total", false, 0)).await;
    assert_eq!(st, 200, "{r}");
    assert_eq!(
        (r["active"].clone(), r["formBox"].clone()),
        (json!(false), json!(200))
    );
    // Réactivation : refus de règle ; suppression : employé, 409.
    let (st, r) = put(&app, &chemin, &s.jwt, corps("Total", true, 1)).await;
    assert_eq!((st, erreur(&r).0), (400, "VALIDATION_ERROR"), "{r}");
    let (st, r) = delete(&app, &chemin, &s.jwt, Some(json!({ "version": 1 }))).await;
    assert_eq!((st, erreur(&r).0), (409, "VAT_CODE_IN_USE"), "{r}");
}

/// AC-3 — `PUT` et `DELETE` d'un taux d'une autre juridiction → `404` ;
/// `GET /vat-rates` ne le rend pas, l'historique le rend avec `jurisdiction`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_taux_etranger_est_invisible_des_routes_suisses(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let id: i64 = sqlx::query_scalar(
        "INSERT INTO vat_rates (company_id, jurisdiction, category, label, rate, valid_from) \
         VALUES (?, 'DE', 'normal', 'Normal DE', 19.00, '2020-01-01') RETURNING id",
    )
    .bind(s.id)
    .fetch_one(&pool)
    .await
    .unwrap();
    let (st, v) = get(&app, "/api/v1/vat-rates", &s.jwt).await;
    assert_eq!(st, 200);
    let l = v.as_array().unwrap();
    assert!(
        l.iter().all(|r| r["id"] != id && r["jurisdiction"] == "CH"),
        "{v}"
    );
    let (_, v) = get(&app, "/api/v1/vat-rates?history=true", &s.jwt).await;
    let de = v
        .as_array()
        .unwrap()
        .iter()
        .find(|r| r["id"] == id)
        .unwrap()
        .clone();
    assert_eq!(de["jurisdiction"], "DE");

    let (st, r) = put(
        &app,
        &format!("/api/v1/vat-rates/{id}"),
        &s.jwt,
        json!({ "label": "x", "validTo": null, "active": true, "version": 0 }),
    )
    .await;
    assert_eq!(st, 404, "{r}");
    let (st, r) = delete(
        &app,
        &format!("/api/v1/vat-rates/{id}"),
        &s.jwt,
        Some(json!({ "version": 0 })),
    )
    .await;
    assert_eq!(st, 404, "{r}");
    let (version, actif): (i32, bool) =
        sqlx::query_as("SELECT version, active FROM vat_rates WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((version, actif), (0, true));
}

// ---------------------------------------------------------------------------
// AC-12 — GET /vat-rates : sans taux échu, à une date sur demande
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn vat_rates_sans_taux_echu_et_a_une_date(pool: MySqlPool) {
    let (app, s) = montage(&pool).await;
    let aujourdhui = common::jour::aujourd_hui_test();
    // Un taux échu (fin aujourd'hui, borne exclue ; début après 2023, pour ne pas
    // paraître à la date de 2023 testée plus bas) et un taux futur (début dans un
    // an), catégorie libre.
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from, valid_to) \
         VALUES (?, 'custom', 'échu', 11.00, ?, ?), \
                (?, 'custom', 'futur', 12.00, ?, NULL)",
    )
    .bind(s.id)
    .bind(aujourdhui - chrono::Days::new(30))
    .bind(aujourdhui)
    .bind(s.id)
    .bind(aujourdhui + chrono::Days::new(365))
    .execute(&pool)
    .await
    .unwrap();
    let taux = |v: &Value| -> Vec<String> {
        v.as_array()
            .unwrap()
            .iter()
            .map(|r| r["rate"].as_str().unwrap().to_string())
            .collect()
    };
    let (st, v) = get(&app, "/api/v1/vat-rates", &s.jwt).await;
    assert_eq!(st, 200);
    let t = taux(&v);
    assert!(!t.contains(&"11.00".to_string()), "échu présent : {t:?}");
    assert!(t.contains(&"12.00".to_string()), "futur absent : {t:?}");

    let (st, _) = post(&app, "/api/v1/vat-codes/swiss-set", &s.jwt, json!({})).await;
    assert_eq!(st, 200);
    // Par défaut, les taux 2018-2023 n'apparaissent pas.
    let (_, v) = get(&app, "/api/v1/vat-rates", &s.jwt).await;
    assert!(!taux(&v).contains(&"7.70".to_string()));
    // À une date de 2023 : les quatre taux de 2018-2023, et non 8.10.
    let (st, v) = get(&app, "/api/v1/vat-rates?date=2023-06-30", &s.jwt).await;
    assert_eq!(st, 200, "{v}");
    assert_eq!(taux(&v), ["7.70", "3.70", "2.50", "0.00"]);
    // L'historique les montre tous.
    let (_, v) = get(&app, "/api/v1/vat-rates?history=true", &s.jwt).await;
    assert_eq!(v.as_array().unwrap().len(), 10);
    // Refus.
    for q in [
        "date=2023-13-01",
        "date=hier",
        "date=0999-12-31",
        "date=2023-06-30&history=true",
    ] {
        let (st, _) = get(&app, &format!("/api/v1/vat-rates?{q}"), &s.jwt).await;
        assert_eq!(st, 400, "{q}");
    }
}
