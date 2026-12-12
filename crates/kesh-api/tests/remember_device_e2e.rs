//! Story 2067a (CR #2067) — la session « rester connecté sur cet appareil », côté
//! serveur.
//!
//! Une connexion qui le demande (`rememberDevice: true`), quand l'Administrateur n'a
//! pas coupé la fonction, porte une échéance **absolue** (connexion + D jours) : la
//! ligne `refresh_tokens` est marquée (`remember_device`), `expires_at` et `idle_exp`
//! valent cette échéance, le renouvellement la recopie, le battement ne l'écrit pas,
//! couper la fonction ferme les sessions marquées. Les jetons sont lus par
//! `jsonwebtoken` en `serde_json::Value`. Données synthétiques seulement.

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::{NaiveDateTime, TimeDelta, Utc};
use jsonwebtoken::{Algorithm, DecodingKey, Validation};
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::installation_settings::{self, SettingsChange};
use kesh_db::repositories::{companies, users};
use serde_json::{Value, json};
use sqlx::MySqlPool;

mod common;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const PASSWORD: &str = "remember-device-password-12";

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
        "remember-admin-password".to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    )
    .with_test_mode(true)
}

async fn spawn_app(pool: MySqlPool) -> TestApp {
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
    let state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n);
    let app = build_router(state, "nonexistent-static-dir".to_string());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind");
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
            Err(e) => panic!("test server did not become ready within 2s: {e}"),
        }
    }
    TestApp {
        base_url: format!("http://{addr}"),
        client: reqwest::Client::new(),
    }
}

async fn create_user(pool: &MySqlPool, username: &str, role: Role) -> i64 {
    if companies::find_by_id(pool, 1).await.unwrap().is_none() {
        sqlx::query(
            "INSERT INTO companies (id, name, address, org_type, accounting_language, instance_language) \
             VALUES (1, 'Test Company', 'Test Address', 'Independant', 'FR', 'FR')",
        )
        .execute(pool)
        .await
        .expect("company insert");
    }
    users::create(
        pool,
        NewUser {
            username: username.to_string(),
            password_hash: hash_password(PASSWORD).unwrap(),
            role,
            active: true,
            company_id: 1,
            email: None,
        },
    )
    .await
    .expect("user create")
    .id
}

async fn login_raw(app: &TestApp, username: &str, remember: Option<bool>) -> reqwest::Response {
    let mut body = json!({ "username": username, "password": PASSWORD });
    if let Some(r) = remember {
        body["rememberDevice"] = json!(r);
    }
    app.client
        .post(app.url("/api/v1/auth/login"))
        .json(&body)
        .send()
        .await
        .unwrap()
}

/// Connexion : (jeton d'accès, jeton de renouvellement, corps, `Max-Age` du cookie de renouvellement).
async fn login(
    app: &TestApp,
    username: &str,
    remember: Option<bool>,
) -> (String, String, Value, Option<i64>) {
    let resp = login_raw(app, username, remember).await;
    assert_eq!(resp.status(), 200, "login");
    let max_age = resp
        .headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|h| h.to_str().ok())
        .find(|c| c.starts_with("kesh_refresh_token="))
        .and_then(|c| {
            c.split(';')
                .find_map(|p| p.trim().strip_prefix("Max-Age="))
                .and_then(|v| v.parse().ok())
        });
    let body: Value = resp.json().await.unwrap();
    (
        body["accessToken"].as_str().unwrap().to_string(),
        body["refreshToken"].as_str().unwrap().to_string(),
        body,
        max_age,
    )
}

fn claims(token: &str) -> Value {
    let mut v = Validation::new(Algorithm::HS256);
    v.validate_exp = false;
    v.required_spec_claims = Default::default();
    jsonwebtoken::decode::<Value>(token, &DecodingKey::from_secret(TEST_JWT_SECRET), &v)
        .expect("décodage du jeton")
        .claims
}

/// (échéance, marquée, révoquée ?) de la ligne du jeton clair `token`.
async fn row(pool: &MySqlPool, token: &str) -> (NaiveDateTime, bool, bool) {
    sqlx::query_as::<_, (NaiveDateTime, bool, Option<NaiveDateTime>)>(
        "SELECT expires_at, remember_device, revoked_at FROM refresh_tokens WHERE token = ?",
    )
    .bind(common::independent_refresh_digest(token))
    .fetch_one(pool)
    .await
    .map(|(e, m, r)| (e, m, r.is_some()))
    .expect("ligne refresh_tokens")
}

fn assert_close(actual: NaiveDateTime, expected: NaiveDateTime, what: &str) {
    let d = (actual - expected).num_milliseconds().abs();
    assert!(d <= 3_000, "{what} : {actual} au lieu de {expected}");
}

async fn heartbeat(app: &TestApp, access: &str, refresh: &str) -> reqwest::Response {
    app.client
        .post(app.url("/api/v1/auth/activity"))
        .header(
            "Cookie",
            format!("kesh_access_token={access}; kesh_refresh_token={refresh}"),
        )
        .json(&json!({ "idleMs": 0 }))
        .send()
        .await
        .unwrap()
}

async fn count_audit(pool: &MySqlPool, action: &str) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = ?")
        .bind(action)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn change(
    pool: &MySqlPool,
    version: i32,
    c: SettingsChange,
) -> installation_settings::SettingsUpdate {
    installation_settings::update_settings(pool, version, 1, c, Utc::now().naive_utc())
        .await
        .expect("update_settings")
}

// --- T-1 / T-2 connexion ----------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_marquee_porte_l_echeance_absolue(pool: MySqlPool) {
    create_user(&pool, "alice", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let before = Utc::now().naive_utc();
    let (at, rt, body, max_age) = login(&app, "alice", Some(true)).await;
    let (exp, marquee, _) = row(&pool, &rt).await;
    assert!(marquee, "ligne marquée");
    assert_close(
        exp,
        before + TimeDelta::days(30),
        "échéance = connexion + D",
    );
    let c = claims(&at);
    assert_eq!(c["idle_exp"].as_i64(), Some(exp.and_utc().timestamp()));
    assert_eq!(c["remember"], true);
    assert_eq!(body["rememberDevice"], true);
    let ma = max_age.expect("Max-Age du cookie de renouvellement");
    assert!(
        (30 * 86_400 - 5..=30 * 86_400).contains(&ma),
        "Max-Age = secondes restantes, obtenu {ma}"
    );
    assert_eq!(count_audit(&pool, "auth.remember_device_login").await, 1);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn login_ordinaire_reste_ordinaire(pool: MySqlPool) {
    create_user(&pool, "bob", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    for flag in [None, Some(false)] {
        let (at, rt, body, _) = login(&app, "bob", flag).await;
        let (exp, marquee, _) = row(&pool, &rt).await;
        assert!(!marquee);
        assert!(
            exp < Utc::now().naive_utc() + TimeDelta::hours(2),
            "échéance d'inactivité"
        );
        assert!(claims(&at).get("remember").is_none(), "claim absent");
        assert_eq!(body["rememberDevice"], false);
    }
    assert_eq!(count_audit(&pool, "auth.remember_device_login").await, 0);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn fonction_coupee_ignore_la_demande(pool: MySqlPool) {
    create_user(&pool, "carol", Role::Comptable).await;
    change(
        &pool,
        0,
        SettingsChange {
            remember_device_enabled: Some(false),
            ..Default::default()
        },
    )
    .await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt, body, _) = login(&app, "carol", Some(true)).await;
    assert!(!row(&pool, &rt).await.1, "session ordinaire");
    assert_eq!(body["rememberDevice"], false);
}

// --- T-3 renouvellement, T-4 battement ------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn renouvellement_recopie_echeance_et_marque(pool: MySqlPool) {
    create_user(&pool, "dave", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt, _, _) = login(&app, "dave", Some(true)).await;
    let (exp, _, _) = row(&pool, &rt).await;
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({ "refreshToken": rt }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let new_rt = body["refreshToken"].as_str().unwrap();
    let (exp2, marquee2, _) = row(&pool, new_rt).await;
    assert!(marquee2, "marque recopiée");
    assert_eq!(exp2, exp, "échéance recopiée, jamais recalculée");
    let c = claims(body["accessToken"].as_str().unwrap());
    assert_eq!(c["remember"], true);
    assert_eq!(c["idle_exp"].as_i64(), Some(exp.and_utc().timestamp()));
    assert_eq!(body["rememberDevice"], true);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn battement_d_une_ligne_marquee_n_ecrit_rien(pool: MySqlPool) {
    create_user(&pool, "erin", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (at, rt, _, _) = login(&app, "erin", Some(true)).await;
    let (avant, _, _) = row(&pool, &rt).await;
    let resp = heartbeat(&app, &at, &rt).await;
    assert_eq!(resp.status(), 200);
    assert_eq!(row(&pool, &rt).await.0, avant, "aucune écriture");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn battement_d_une_ligne_marquee_revoquee_ou_echue_rend_401(pool: MySqlPool) {
    create_user(&pool, "fred", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (at, rt, _, _) = login(&app, "fred", Some(true)).await;
    sqlx::query("UPDATE refresh_tokens SET expires_at = ? WHERE token = ?")
        .bind(Utc::now().naive_utc() - TimeDelta::seconds(5))
        .bind(common::independent_refresh_digest(&rt))
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(heartbeat(&app, &at, &rt).await.status(), 401, "échue");

    let (at2, rt2, _, _) = login(&app, "fred", Some(true)).await;
    sqlx::query("UPDATE refresh_tokens SET revoked_at = NOW(3) WHERE token = ?")
        .bind(common::independent_refresh_digest(&rt2))
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(heartbeat(&app, &at2, &rt2).await.status(), 401, "révoquée");
}

// --- T-6 coupure --------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn couper_la_fonction_ferme_les_marquees_et_laisse_les_autres(pool: MySqlPool) {
    create_user(&pool, "gina", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (_a1, marquee, _, _) = login(&app, "gina", Some(true)).await;
    let (_a2, ordinaire, _, _) = login(&app, "gina", None).await;
    let up = change(
        &pool,
        0,
        SettingsChange {
            remember_device_enabled: Some(false),
            ..Default::default()
        },
    )
    .await;
    assert_eq!(up.revoked_sessions, Some(1));
    assert!(row(&pool, &marquee).await.2, "marquée révoquée");
    assert!(!row(&pool, &ordinaire).await.2, "ordinaire intacte");
    assert_eq!(
        count_audit(&pool, "admin.remember_device_disabled").await,
        1
    );

    // Réactiver ne rouvre rien ; changer D seul ne révoque rien.
    let up = change(
        &pool,
        up.settings.version,
        SettingsChange {
            remember_device_enabled: Some(true),
            ..Default::default()
        },
    )
    .await;
    assert_eq!(up.revoked_sessions, None);
    assert!(row(&pool, &marquee).await.2);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn changer_d_ne_revoque_rien(pool: MySqlPool) {
    create_user(&pool, "hugo", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (_a, rt, _, _) = login(&app, "hugo", Some(true)).await;
    let up = change(
        &pool,
        0,
        SettingsChange {
            remember_device_days: Some(7),
            ..Default::default()
        },
    )
    .await;
    assert_eq!(up.revoked_sessions, None);
    let (exp, _, revoquee) = row(&pool, &rt).await;
    assert!(!revoquee);
    assert!(
        exp > Utc::now().naive_utc() + TimeDelta::days(29),
        "échéance gardée"
    );
}

// --- T-23 /health -------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn health_expose_l_interrupteur(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let b: Value = app
        .client
        .get(app.url("/health"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(b["rememberDeviceEnabled"], true);
    change(
        &pool,
        0,
        SettingsChange {
            remember_device_enabled: Some(false),
            ..Default::default()
        },
    )
    .await;
    let b: Value = app
        .client
        .get(app.url("/health"))
        .send()
        .await
        .unwrap()
        .json()
        .await
        .unwrap();
    assert_eq!(b["rememberDeviceEnabled"], false);
}
