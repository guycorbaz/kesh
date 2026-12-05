//! E2E des routes de configuration des rappels (Story 21-3, #231) — RBAC, IDOR,
//! verrou optimiste, seed lazy au premier GET.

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
use kesh_db::repositories::{companies, users};
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const TEST_ADMIN_PASSWORD: &str = "e2e-test-admin-password";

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
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(2);
    loop {
        match tokio::net::TcpStream::connect(addr).await {
            Ok(_) => break,
            Err(_) if std::time::Instant::now() < deadline => {
                tokio::time::sleep(std::time::Duration::from_millis(5)).await;
            }
            Err(e) => panic!("test server not ready: {e}"),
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
        &EncodingKey::from_secret(TEST_JWT_SECRET),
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

/// GET settings sur une company fraîche → seed lazy : 3 niveaux + grâce 5.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_settings_seeds_defaults(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let cid = create_company(&pool, "Seed Co").await;
    let admin = create_user(&pool, "admin1", Role::Admin, cid).await;
    let token = forge_jwt(admin, "Admin", cid);

    let res = app
        .client
        .get(app.url("/api/v1/company/dunning-settings"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 200);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["gracePeriodDays"], 5);
    assert!(!body["seededAt"].is_null());

    // Les 3 niveaux par défaut sont visibles.
    let levels: Vec<Value> = app
        .client
        .get(app.url("/api/v1/dunning-levels"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(levels.len(), 3);
}

/// Créer un niveau : Admin OK, Comptable → 403.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_level_rbac(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let cid = create_company(&pool, "RBAC Co").await;
    let admin = create_user(&pool, "admin1", Role::Admin, cid).await;
    let comptable = create_user(&pool, "compt1", Role::Comptable, cid).await;
    // Story 90-3 : des frais exigent un compte de produit des frais utilisable.
    designate_fee_account(&pool, cid).await;

    let payload = json!({ "delayDays": 7, "feeAmount": "15.00" });

    let admin_res = app
        .client
        .post(app.url("/api/v1/dunning-levels"))
        .bearer_auth(forge_jwt(admin, "Admin", cid))
        .json(&payload)
        .send()
        .await
        .unwrap();
    assert_eq!(admin_res.status(), 201);

    let comptable_res = app
        .client
        .post(app.url("/api/v1/dunning-levels"))
        .bearer_auth(forge_jwt(comptable, "Comptable", cid))
        .json(&payload)
        .send()
        .await
        .unwrap();
    assert_eq!(comptable_res.status(), 403);
}

/// PUT settings avec version périmée → 409.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_settings_stale_version_409(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let cid = create_company(&pool, "Conflict Co").await;
    let admin = create_user(&pool, "admin1", Role::Admin, cid).await;
    let token = forge_jwt(admin, "Admin", cid);

    // 1er GET seede + pose version.
    app.client
        .get(app.url("/api/v1/company/dunning-settings"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();

    let res = app
        .client
        .put(app.url("/api/v1/company/dunning-settings"))
        .bearer_auth(&token)
        .json(&json!({ "gracePeriodDays": 10, "version": 999 }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 409);
}

/// #949 — le délai d'un niveau est borné à 1825 jours : 1825 passe, 1826 rend 400 (POST et PUT).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn delay_days_bounded_to_1825(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let cid = create_company(&pool, "Borne Delai Co").await;
    let admin = create_user(&pool, "admin1", Role::Admin, cid).await;
    let token = forge_jwt(admin, "Admin", cid);

    let post = |delay: i64| {
        app.client
            .post(app.url("/api/v1/dunning-levels"))
            .bearer_auth(&token)
            .json(&json!({ "delayDays": delay, "feeAmount": "0.00" }))
            .send()
    };
    let refused = post(1826).await.unwrap();
    assert_eq!(refused.status(), 400);
    let body: Value = refused.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let ok = post(1825).await.unwrap();
    assert_eq!(ok.status(), 201);
    let created: Value = ok.json().await.unwrap();

    let put = |delay: i64| {
        app.client
            .put(app.url(&format!("/api/v1/dunning-levels/{}", created["id"])))
            .bearer_auth(&token)
            .json(
                &json!({ "delayDays": delay, "feeAmount": "0.00", "version": created["version"] }),
            )
            .send()
    };
    assert_eq!(put(1826).await.unwrap().status(), 400);
    assert_eq!(put(1825).await.unwrap().status(), 200);
}

/// #949 — la période de grâce est bornée à 1825 jours : 1825 passe, 1826 rend 400.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn grace_period_bounded_to_1825(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let cid = create_company(&pool, "Borne Grace Co").await;
    let admin = create_user(&pool, "admin1", Role::Admin, cid).await;
    let token = forge_jwt(admin, "Admin", cid);

    let seeded: Value = app
        .client
        .get(app.url("/api/v1/company/dunning-settings"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let version = seeded["version"].as_i64().unwrap();

    let put = |grace: i64, version: i64| {
        app.client
            .put(app.url("/api/v1/company/dunning-settings"))
            .bearer_auth(&token)
            .json(&json!({ "gracePeriodDays": grace, "version": version }))
            .send()
    };
    let refused = put(1826, version).await.unwrap();
    assert_eq!(refused.status(), 400);
    let body: Value = refused.json().await.unwrap();
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");
    let ok = put(1825, version).await.unwrap();
    assert_eq!(ok.status(), 200);
    let updated: Value = ok.json().await.unwrap();
    assert_eq!(updated["gracePeriodDays"], 1825);
}

/// IDOR : modifier un niveau d'une autre company → 404 (jamais 403, anti-énumération).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_level_cross_tenant_404(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let cid_a = create_company(&pool, "Co A").await;
    let cid_b = create_company(&pool, "Co B").await;
    let admin_a = create_user(&pool, "admin_a", Role::Admin, cid_a).await;
    let admin_b = create_user(&pool, "admin_b", Role::Admin, cid_b).await;
    // Story 90-3 : des frais exigent un compte de produit des frais utilisable.
    designate_fee_account(&pool, cid_a).await;

    // A crée un niveau.
    let created: Value = app
        .client
        .post(app.url("/api/v1/dunning-levels"))
        .bearer_auth(forge_jwt(admin_a, "Admin", cid_a))
        .json(&json!({ "delayDays": 7, "feeAmount": "15.00" }))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    let level_id = created["id"].as_i64().unwrap();

    // B tente de le modifier → 404 (scopé company_id, pas 403).
    let res = app
        .client
        .put(app.url(&format!("/api/v1/dunning-levels/{level_id}")))
        .bearer_auth(forge_jwt(admin_b, "Admin", cid_b))
        .json(&json!({ "delayDays": 99, "feeAmount": "0.00", "version": 0 }))
        .send()
        .await
        .unwrap();
    assert_eq!(res.status(), 404);
}

// ---------------------------------------------------------------------------
// Story 90-3 (#1876) — des frais de rappel exigent un compte de produit des
// frais utilisable. Rouges avant la story : création et modification d'un
// niveau à frais sans compte, compte archivé, effacement du compte, règle (j),
// « 0.01 ». Les autres sont des gardes (de non-régression ou d'ordre des
// contrôles), vertes avant la story.
// ---------------------------------------------------------------------------

/// Société + administrateur ; rend `(company_id, jeton)`.
async fn admin_company(pool: &MySqlPool, name: &str) -> (i64, String) {
    let cid = create_company(pool, name).await;
    let admin = create_user(pool, &format!("admin-{cid}"), Role::Admin, cid).await;
    (cid, forge_jwt(admin, "Admin", cid))
}

/// Désigne un compte de produit des frais de rappel utilisable (fixture SQL).
async fn designate_fee_account(pool: &MySqlPool, cid: i64) -> i64 {
    kesh_db::test_fixtures::designate_dunning_fee_account(pool, cid)
        .await
        .unwrap()
}

/// Archive le compte (`active = FALSE`) : désigné, mais plus utilisable.
async fn archive_account(pool: &MySqlPool, account_id: i64) {
    sqlx::query("UPDATE accounts SET active = FALSE WHERE id = ?")
        .bind(account_id)
        .execute(pool)
        .await
        .unwrap();
}

async fn count(pool: &MySqlPool, sql: &str, cid: i64) -> i64 {
    sqlx::query_scalar::<_, i64>(sql)
        .bind(cid)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn level_count(pool: &MySqlPool, cid: i64) -> i64 {
    count(
        pool,
        "SELECT COUNT(*) FROM dunning_levels WHERE company_id = ?",
        cid,
    )
    .await
}

async fn audit_count(pool: &MySqlPool, action: &str) -> i64 {
    sqlx::query_scalar::<_, i64>("SELECT COUNT(*) FROM audit_log WHERE action = ?")
        .bind(action)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Insère un niveau directement (donnée existante, hors handler) ; rend son id.
async fn insert_level(pool: &MySqlPool, cid: i64, number: i16, fee: &str) -> i64 {
    sqlx::query(
        "INSERT INTO dunning_levels (company_id, level_number, delay_days, fee_amount, version) \
         VALUES (?, ?, 10, ?, 0)",
    )
    .bind(cid)
    .bind(number)
    .bind(fee.parse::<rust_decimal::Decimal>().unwrap())
    .execute(pool)
    .await
    .unwrap()
    .last_insert_id() as i64
}

async fn post_level(app: &TestApp, token: &str, fee: &str) -> reqwest::Response {
    app.client
        .post(app.url("/api/v1/dunning-levels"))
        .bearer_auth(token)
        .json(&json!({ "delayDays": 7, "feeAmount": fee }))
        .send()
        .await
        .unwrap()
}

async fn put_level(
    app: &TestApp,
    token: &str,
    id: i64,
    delay: i64,
    fee: &str,
    version: i64,
) -> reqwest::Response {
    app.client
        .put(app.url(&format!("/api/v1/dunning-levels/{id}")))
        .bearer_auth(token)
        .json(&json!({ "delayDays": delay, "feeAmount": fee, "version": version }))
        .send()
        .await
        .unwrap()
}

async fn get_settings(app: &TestApp, token: &str) -> Value {
    app.client
        .get(app.url("/api/v1/company/dunning-settings"))
        .bearer_auth(token)
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap()
}

async fn put_settings(app: &TestApp, token: &str, body: Value) -> reqwest::Response {
    app.client
        .put(app.url("/api/v1/company/dunning-settings"))
        .bearer_auth(token)
        .json(&body)
        .send()
        .await
        .unwrap()
}

async fn assert_fee_account_required(res: reqwest::Response) {
    assert_eq!(res.status(), 400);
    let body: Value = res.json().await.unwrap();
    assert_eq!(body["error"]["code"], "DUNNING_FEE_ACCOUNT_REQUIRED");
    let message = body["error"]["message"].as_str().unwrap_or_default();
    assert!(
        message.contains("compte de produit des frais de rappel"),
        "message traduit attendu, reçu : {message}"
    );
}

/// AC 1 (rouge) : création à frais sans compte → 400, rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_fee_level_without_account_refused(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (cid, token) = admin_company(&pool, "Frais Sans Compte").await;
    let levels_before = level_count(&pool, cid).await;
    let audit_before = audit_count(&pool, "dunning_level.created").await;

    assert_fee_account_required(post_level(&app, &token, "15.00").await).await;

    assert_eq!(level_count(&pool, cid).await, levels_before);
    assert_eq!(
        audit_count(&pool, "dunning_level.created").await,
        audit_before
    );
}

/// AC 1, comparaison décimale : « 0.01 » refusé (rouge) ; « 0 », « 0.0 » et
/// « 0.00 » valent zéro et passent sans compte (gardes).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fee_zero_is_decimal_zero(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (_cid, token) = admin_company(&pool, "Zero Decimal").await;

    for zero in ["0", "0.0", "0.00"] {
        assert_eq!(
            post_level(&app, &token, zero).await.status(),
            201,
            "frais {zero}"
        );
    }
    assert_fee_account_required(post_level(&app, &token, "0.01").await).await;
}

/// AC 1 (garde) : avec un compte utilisable, frais > 0 → 201 comme avant.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_fee_level_with_account_accepted(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (cid, token) = admin_company(&pool, "Frais Avec Compte").await;
    designate_fee_account(&pool, cid).await;
    assert_eq!(post_level(&app, &token, "15.00").await.status(), 201);
}

/// AC 2 (rouge) : compte désigné puis archivé — désigné n'est pas utilisable.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_fee_level_with_archived_account_refused(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (cid, token) = admin_company(&pool, "Compte Archive").await;
    let account = designate_fee_account(&pool, cid).await;
    archive_account(&pool, account).await;
    assert_fee_account_required(post_level(&app, &token, "15.00").await).await;
}

/// AC 2 (rouge) : un niveau existant à 20.00 dont seul le délai change est
/// refusé sans compte, version et audit inchangés ; ramené à 0.00 il passe (garde).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_fee_level_without_account_refused(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (cid, token) = admin_company(&pool, "Modif Sans Compte").await;
    let id = insert_level(&pool, cid, 1, "20.00").await;
    let audit_before = audit_count(&pool, "dunning_level.updated").await;

    assert_fee_account_required(put_level(&app, &token, id, 15, "20.00", 0).await).await;
    assert_fee_account_required(put_level(&app, &token, id, 10, "5.00", 0).await).await;
    let (version, delay): (i32, i32) =
        sqlx::query_as("SELECT version, delay_days FROM dunning_levels WHERE id = ?")
            .bind(id)
            .fetch_one(&pool)
            .await
            .unwrap();
    assert_eq!((version, delay), (0, 10));
    assert_eq!(
        audit_count(&pool, "dunning_level.updated").await,
        audit_before
    );

    // Garde : frais ramenés à 0.00 → 200.
    assert_eq!(
        put_level(&app, &token, id, 15, "0.00", 0).await.status(),
        200
    );
}

/// Garde : un niveau à frais modifié avec un compte utilisable passe (200).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_fee_level_with_account_accepted(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (cid, token) = admin_company(&pool, "Modif Avec Compte").await;
    designate_fee_account(&pool, cid).await;
    let id = insert_level(&pool, cid, 1, "20.00").await;
    assert_eq!(
        put_level(&app, &token, id, 15, "25.00", 0).await.status(),
        200
    );
}

/// Ordre des contrôles (gardes) : un 400 ne masque ni un 409 ni un 404.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_fee_level_checks_order(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (cid, token) = admin_company(&pool, "Ordre Controles").await;
    let id = insert_level(&pool, cid, 1, "20.00").await;

    assert_eq!(
        put_level(&app, &token, id, 10, "20.00", 7).await.status(),
        409,
        "version périmée"
    );
    assert_eq!(
        put_level(&app, &token, id + 100_000, 10, "20.00", 0)
            .await
            .status(),
        404,
        "id inexistant"
    );
}

/// AC 3 (rouge) : effacer un compte désigné quand un niveau porte des frais → 400,
/// compte relu inchangé, version inchangée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn clearing_fee_account_with_fee_level_refused(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (cid, token) = admin_company(&pool, "Effacement Refuse").await;
    let account = designate_fee_account(&pool, cid).await;
    let settings = get_settings(&app, &token).await;
    let version = settings["version"].as_i64().unwrap();
    insert_level(&pool, cid, 9, "20.00").await;
    let audit_before = audit_count(&pool, "company_dunning_settings.updated").await;

    let res = put_settings(
        &app,
        &token,
        json!({ "gracePeriodDays": 5, "feeIncomeAccountId": null, "version": version }),
    )
    .await;
    assert_fee_account_required(res).await;

    let after = get_settings(&app, &token).await;
    assert_eq!(after["feeIncomeAccountId"], json!(account));
    assert_eq!(after["version"], json!(version));
    assert_eq!(
        audit_count(&pool, "company_dunning_settings.updated").await,
        audit_before,
        "un refus n'écrit aucun audit"
    );
}

/// Règle (j) (rouge) : le compte désigné mais archivé compte comme désigné pour
/// l'effacement : refusé tant qu'un niveau porte des frais.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn clearing_archived_fee_account_with_fee_level_refused(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (cid, token) = admin_company(&pool, "Effacement Archive").await;
    let account = designate_fee_account(&pool, cid).await;
    let version = get_settings(&app, &token).await["version"]
        .as_i64()
        .unwrap();
    insert_level(&pool, cid, 9, "20.00").await;
    archive_account(&pool, account).await;
    let audit_before = audit_count(&pool, "company_dunning_settings.updated").await;

    let res = put_settings(
        &app,
        &token,
        json!({ "gracePeriodDays": 5, "feeIncomeAccountId": null, "version": version }),
    )
    .await;
    assert_fee_account_required(res).await;
    assert_eq!(
        get_settings(&app, &token).await["feeIncomeAccountId"],
        json!(account)
    );
    assert_eq!(
        audit_count(&pool, "company_dunning_settings.updated").await,
        audit_before,
        "un refus n'écrit aucun audit"
    );
}

/// AC 3 (garde d'ordre) : version périmée → 409, même si l'effacement serait refusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn clearing_fee_account_stale_version_409(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (cid, token) = admin_company(&pool, "Effacement Perime").await;
    designate_fee_account(&pool, cid).await;
    let version = get_settings(&app, &token).await["version"]
        .as_i64()
        .unwrap();
    insert_level(&pool, cid, 9, "20.00").await;

    let res = put_settings(
        &app,
        &token,
        json!({ "gracePeriodDays": 5, "feeIncomeAccountId": null, "version": version + 7 }),
    )
    .await;
    assert_eq!(res.status(), 409);
}

/// AC 3 (garde) : tous les niveaux à 0.00 → l'effacement passe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn clearing_fee_account_without_fee_levels_accepted(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (cid, token) = admin_company(&pool, "Effacement Libre").await;
    designate_fee_account(&pool, cid).await;
    let version = get_settings(&app, &token).await["version"]
        .as_i64()
        .unwrap();
    insert_level(&pool, cid, 9, "0.00").await;
    // Le seed a pu poser ses niveaux : les ramener tous à 0.00.
    sqlx::query("UPDATE dunning_levels SET fee_amount = 0 WHERE company_id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();

    let res = put_settings(
        &app,
        &token,
        json!({ "gracePeriodDays": 5, "feeIncomeAccountId": null, "version": version }),
    )
    .await;
    assert_eq!(res.status(), 200);
    assert!(get_settings(&app, &token).await["feeIncomeAccountId"].is_null());
}

/// AC 3 (gardes) : sur une installation sans compte et avec des niveaux à frais
/// (données existantes), la grâce seule (champ absent) passe, et un `null` qui
/// n'efface rien passe aussi, grâce modifiée dans la même requête.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn null_or_absent_without_designated_account_accepted(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (cid, token) = admin_company(&pool, "Sans Compte Grace").await;
    let version = get_settings(&app, &token).await["version"]
        .as_i64()
        .unwrap();
    sqlx::query("UPDATE dunning_levels SET fee_amount = 20 WHERE company_id = ?")
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    insert_level(&pool, cid, 9, "40.00").await;

    let res = put_settings(
        &app,
        &token,
        json!({ "gracePeriodDays": 6, "version": version }),
    )
    .await;
    assert_eq!(res.status(), 200, "grâce seule");
    let version: i64 = res.json::<Value>().await.unwrap()["version"]
        .as_i64()
        .unwrap();

    let res = put_settings(
        &app,
        &token,
        json!({ "gracePeriodDays": 7, "feeIncomeAccountId": null, "version": version }),
    )
    .await;
    assert_eq!(res.status(), 200, "null sur un compte déjà absent");
}

/// Garde : la suppression d'un niveau à frais n'est jamais refusée, même sans compte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn delete_fee_level_without_account_accepted(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let (cid, token) = admin_company(&pool, "Suppression Libre").await;
    let id = insert_level(&pool, cid, 1, "20.00").await;
    let res = app
        .client
        .delete(app.url(&format!("/api/v1/dunning-levels/{id}")))
        .bearer_auth(&token)
        .json(&json!({ "version": 0 }))
        .send()
        .await
        .unwrap();
    assert!(
        res.status() == 200 || res.status() == 204,
        "statut {}",
        res.status()
    );
}
