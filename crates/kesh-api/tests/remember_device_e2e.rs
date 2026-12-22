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
    spawn_app_with(pool, test_config()).await
}

async fn spawn_app_with(pool: MySqlPool, config: Config) -> TestApp {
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
    // Story 113-2 (#2070) : le jeton de renouvellement se lit dans le cookie.
    let rt = common::refresh_cookie(&resp);
    let body: Value = resp.json().await.unwrap();
    (
        body["accessToken"].as_str().unwrap().to_string(),
        rt,
        body,
        max_age,
    )
}

fn claims(token: &str) -> Value {
    let mut v = Validation::new(Algorithm::HS256);
    v.validate_exp = false;
    v.required_spec_claims = Default::default();
    jsonwebtoken::decode::<Value>(
        token,
        &DecodingKey::from_secret(TEST_JWT_SECRET).expect("secret de test"),
        &v,
    )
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
    let new_rt = common::refresh_cookie(&resp);
    let body: Value = resp.json().await.unwrap();
    let (exp2, marquee2, _) = row(&pool, &new_rt).await;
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
    // L9 (revue P1) — aucun cookie d'accès réémis ; `idleExpiresIn` = secondes
    // restantes jusqu'à l'échéance absolue (≈ 30 jours), non la durée d'inactivité.
    assert!(
        resp.headers()
            .get_all("set-cookie")
            .iter()
            .all(|c| !c.to_str().unwrap().starts_with("kesh_access_token=")),
        "aucun jeton d'accès réémis"
    );
    let corps: Value = resp.json().await.unwrap();
    let restant = avant.and_utc().timestamp() - Utc::now().timestamp();
    let dit = corps["idleExpiresIn"].as_i64().expect("idleExpiresIn");
    assert!(
        (dit - restant).abs() <= 3 && dit > 29 * 86_400,
        "idleExpiresIn {dit} au lieu de {restant} ± 3 s"
    );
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

// ============================================================================
// Compléments de la recette (T-3b, T-4, T-6 à T-9, T-11 à T-13, T-16 à T-18b, T-20, T-24)
// ============================================================================

use jsonwebtoken::{EncodingKey, Header};

/// Forge un jeton d'accès signé du secret de test : `exp` futur, `idle_exp` à
/// `now + idle_offset`, `remember` posée ou non.
fn forge(user_id: i64, role: &str, idle_offset: i64, remember: bool) -> String {
    let now = Utc::now().timestamp();
    let mut c = json!({
        "sub": user_id.to_string(),
        "role": role,
        "company_id": 1,
        "iat": now,
        "exp": now + 900,
        "idle_exp": now + idle_offset,
    });
    if remember {
        c["remember"] = json!(true);
    }
    jsonwebtoken::encode(
        &Header::new(Algorithm::HS256),
        &c,
        &EncodingKey::from_secret(TEST_JWT_SECRET).expect("secret de test"),
    )
    .unwrap()
}

async fn me_status(app: &TestApp, access: &str) -> u16 {
    app.client
        .get(app.url("/api/v1/auth/me"))
        .header("Authorization", format!("Bearer {access}"))
        .send()
        .await
        .unwrap()
        .status()
        .as_u16()
}

async fn refresh_raw(app: &TestApp, rt: &str) -> reqwest::Response {
    app.client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({ "refreshToken": rt }))
        .send()
        .await
        .unwrap()
}

fn refresh_max_age(resp: &reqwest::Response) -> Option<i64> {
    resp.headers()
        .get_all("set-cookie")
        .iter()
        .filter_map(|h| h.to_str().ok())
        .find(|c| c.starts_with("kesh_refresh_token="))
        .and_then(|c| {
            c.split(';')
                .find_map(|p| p.trim().strip_prefix("Max-Age="))
                .and_then(|v| v.parse().ok())
        })
}

fn bearer(app: &TestApp, rb: reqwest::RequestBuilder, jwt: &str) -> reqwest::RequestBuilder {
    let _ = app;
    rb.header("Authorization", format!("Bearer {jwt}"))
}

/// T-4 (AC 3b, M2, M3) — trois renouvellements : même échéance, même marque, même
/// `idle_exp`, `Max-Age` du cookie = secondes restantes (T-20, M7).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn trois_renouvellements_gardent_echeance_marque_et_max_age(pool: MySqlPool) {
    create_user(&pool, "iris", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    // D = 7 jours, distinct du plafond ordinaire (30 jours) : un `Max-Age` pris au
    // plafond ordinaire ne passe pas pour l'échéance restante.
    change(
        &pool,
        0,
        SettingsChange {
            remember_device_days: Some(7),
            ..Default::default()
        },
    )
    .await;
    let before = Utc::now().naive_utc();
    let (_at, mut rt, _, _) = login(&app, "iris", Some(true)).await;
    let (exp0, _, _) = row(&pool, &rt).await;
    // M5 (revue P1) — le `login` applique le D EN VIGUEUR (7), non le défaut (30) :
    // échéance = connexion + 7 jours, et le journal dit 7.
    assert_close(
        exp0,
        before + TimeDelta::days(7),
        "échéance = connexion + D réglé (7 jours)",
    );
    let details: String = sqlx::query_scalar(
        "SELECT CAST(details_json AS CHAR) FROM audit_log WHERE action = 'auth.remember_device_login'",
    )
    .fetch_one(&pool)
    .await
    .expect("entrée auth.remember_device_login");
    let details: Value = serde_json::from_str(&details).unwrap();
    assert_eq!(details["days"], 7, "le journal dit la durée accordée");
    for tour in 1..=3 {
        let resp = refresh_raw(&app, &rt).await;
        assert_eq!(resp.status(), 200, "tour {tour}");
        let ma = refresh_max_age(&resp).expect("Max-Age du cookie de renouvellement");
        let restant = (exp0.and_utc().timestamp() - Utc::now().timestamp()).max(0);
        assert!(
            (ma - restant).abs() <= 2,
            "tour {tour} : Max-Age {ma} au lieu de {restant} ± 2 s"
        );
        rt = common::refresh_cookie(&resp);
        let body: Value = resp.json().await.unwrap();
        let (exp, marquee, _) = row(&pool, &rt).await;
        assert!(marquee, "tour {tour} : marque");
        assert_eq!(exp, exp0, "tour {tour} : échéance recopiée");
        let c = claims(body["accessToken"].as_str().unwrap());
        assert_eq!(c["remember"], true);
        assert_eq!(c["idle_exp"].as_i64(), Some(exp0.and_utc().timestamp()));
    }
}

/// T-6 (AC 2a, 2c, M4, M12) — jeton `remember = true` dont `idle_exp` est passée
/// d'une seconde, `exp` futur ⇒ 401 ; à `+1 s` ⇒ 200 ; sans tolérance de 60 s.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn requete_refusee_a_l_echeance_absolue_meme_active(pool: MySqlPool) {
    let uid = create_user(&pool, "jules", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    assert_eq!(
        me_status(&app, &forge(uid, "Comptable", 30, true)).await,
        200
    );
    assert_eq!(
        me_status(&app, &forge(uid, "Comptable", -1, true)).await,
        401
    );
}

/// T-7 (AC 2b, M13) — ligne marquée dont l'échéance est passée ⇒ refresh 401.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refresh_refuse_apres_l_echeance_absolue(pool: MySqlPool) {
    create_user(&pool, "karl", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt, _, _) = login(&app, "karl", Some(true)).await;
    sqlx::query("UPDATE refresh_tokens SET expires_at = ? WHERE token = ?")
        .bind(Utc::now().naive_utc() - TimeDelta::seconds(1))
        .bind(common::independent_refresh_digest(&rt))
        .execute(&pool)
        .await
        .unwrap();
    assert_eq!(refresh_raw(&app, &rt).await.status(), 401);
}

/// T-8 (AC 5) — N = 1 minute : la ligne marquée porte l'échéance absolue (D), non
/// l'échéance d'inactivité N ; le jeton d'accès et le renouvellement passent.
/// (Rien ne vieillit ici : la preuve d'un jeton marqué qui passe l'inactivité est T-1
/// et T-6.)
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_ligne_marquee_porte_l_echeance_absolue_et_non_n(pool: MySqlPool) {
    create_user(&pool, "lena", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    change(
        &pool,
        0,
        SettingsChange {
            session_idle_minutes: Some(1),
            ..Default::default()
        },
    )
    .await;
    let (at, rt, _, _) = login(&app, "lena", Some(true)).await;
    // La ligne marquée porte l'échéance absolue, non une échéance d'inactivité de 1 minute.
    let (exp, _, _) = row(&pool, &rt).await;
    assert!(exp > Utc::now().naive_utc() + TimeDelta::days(29));
    assert_eq!(me_status(&app, &at).await, 200);
    assert_eq!(refresh_raw(&app, &rt).await.status(), 200);
}

/// M1 de la revue P2 — deux connexions marquées à la suite donnent **une** entrée
/// d'audit (une par utilisateur et par heure, décision de Guy du 2026-12-12) ; les
/// deux sessions sont créées. Un autre utilisateur a la sienne. Une entrée d'une
/// autre action du même utilisateur n'empêche pas l'écriture (le filtre sur
/// l'action). À 30 minutes, aucune nouvelle entrée ; à 61 minutes, une nouvelle
/// entrée s'écrit. Le test borne la fenêtre entre 30 et 61 minutes ; il ne
/// prouve pas sa durée exacte (60 minutes).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn connexions_marquees_en_boucle_une_seule_entree_d_audit(pool: MySqlPool) {
    let rita = create_user(&pool, "rita", Role::Comptable).await;
    create_user(&pool, "sam", Role::Comptable).await;
    sqlx::query(
        "INSERT INTO audit_log (user_id, action, entity_type, entity_id) \
         VALUES (?, 'test.autre_action', 'test', 1)",
    )
    .bind(rita)
    .execute(&pool)
    .await
    .unwrap();
    let app = spawn_app(pool.clone()).await;
    let (_, rt1, _, _) = login(&app, "rita", Some(true)).await;
    let (_, rt2, _, _) = login(&app, "rita", Some(true)).await;
    assert!(row(&pool, &rt1).await.1 && row(&pool, &rt2).await.1);
    assert_eq!(count_audit(&pool, "auth.remember_device_login").await, 1);
    login(&app, "sam", Some(true)).await;
    assert_eq!(count_audit(&pool, "auth.remember_device_login").await, 2);
    // À 30 minutes : toujours dans la fenêtre, rien ne s'écrit.
    sqlx::query(
        "UPDATE audit_log SET created_at = created_at - INTERVAL 30 MINUTE \
         WHERE action = 'auth.remember_device_login' AND user_id = ?",
    )
    .bind(rita)
    .execute(&pool)
    .await
    .unwrap();
    login(&app, "rita", Some(true)).await;
    assert_eq!(count_audit(&pool, "auth.remember_device_login").await, 2);
    // À 61 minutes : hors de la fenêtre, une nouvelle entrée s'écrit.
    sqlx::query(
        "UPDATE audit_log SET created_at = created_at - INTERVAL 31 MINUTE \
         WHERE action = 'auth.remember_device_login' AND user_id = ?",
    )
    .bind(rita)
    .execute(&pool)
    .await
    .unwrap();
    login(&app, "rita", Some(true)).await;
    assert_eq!(count_audit(&pool, "auth.remember_device_login").await, 3);
}

/// T-3b (AC 3d, M18) — le battement d'un cookie qui n'est pas celui de
/// l'utilisateur du jeton d'accès rend 401, même pour une ligne marquée vivante.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn battement_sur_la_ligne_d_un_autre_utilisateur_rend_401(pool: MySqlPool) {
    create_user(&pool, "marc", Role::Comptable).await;
    create_user(&pool, "nora", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (at_marc, _rt_marc, _, _) = login(&app, "marc", Some(true)).await;
    let (_at_nora, rt_nora, _, _) = login(&app, "nora", Some(true)).await;
    let (avant, _, _) = row(&pool, &rt_nora).await;
    assert_eq!(heartbeat(&app, &at_marc, &rt_nora).await.status(), 401);
    assert_eq!(row(&pool, &rt_nora).await.0, avant, "rien d'écrit");
}

/// T-9 (AC 6) — la déconnexion ferme la session marquée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn deconnexion_ferme_la_session_marquee(pool: MySqlPool) {
    create_user(&pool, "olga", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt, _, _) = login(&app, "olga", Some(true)).await;
    let resp = app
        .client
        .post(app.url("/api/v1/auth/logout"))
        .json(&json!({ "refreshToken": rt }))
        .send()
        .await
        .unwrap();
    assert!(resp.status().is_success());
    assert!(row(&pool, &rt).await.2, "ligne révoquée");
    assert_eq!(refresh_raw(&app, &rt).await.status(), 401);
}

/// T-11 (AC 6) — la réinitialisation du mot de passe par l'administrateur ferme
/// les sessions marquées de l'utilisateur, sans en émettre.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reinitialisation_par_l_administrateur_ferme_la_session_marquee(pool: MySqlPool) {
    let uid = create_user(&pool, "paul", Role::Comptable).await;
    create_user(&pool, "root", Role::Admin).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt, _, _) = login(&app, "paul", Some(true)).await;
    let (admin_at, _, _, _) = login(&app, "root", None).await;
    let resp = bearer(
        &app,
        app.client
            .put(app.url(&format!("/api/v1/users/{uid}/reset-password"))),
        &admin_at,
    )
    .json(&json!({ "newPassword": "un-autre-mot-de-passe-12" }))
    .send()
    .await
    .unwrap();
    assert!(
        resp.status().is_success(),
        "reset-password {}",
        resp.status()
    );
    assert!(row(&pool, &rt).await.2, "ligne révoquée");
    assert_eq!(refresh_raw(&app, &rt).await.status(), 401);
}

/// T-10 (AC 6) — la réinitialisation par courriel (mot de passe oublié) ferme la
/// session marquée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reinitialisation_par_courriel_ferme_la_session_marquee(pool: MySqlPool) {
    let uid = create_user(&pool, "quentin", Role::Comptable).await;
    let mut config = test_config();
    config.forgot_password_enabled = true;
    let app = spawn_app_with(pool.clone(), config).await;
    let (_at, rt, _, _) = login(&app, "quentin", Some(true)).await;
    let jeton = "jeton-de-reinitialisation-de-test-0123456789";
    kesh_db::repositories::password_reset_tokens::create(
        &pool,
        uid,
        &kesh_api::auth::api_key::sha256_hex(jeton),
        Utc::now().naive_utc() + TimeDelta::minutes(30),
    )
    .await
    .unwrap();
    let resp = app
        .client
        .post(app.url("/api/v1/auth/reset-password"))
        .json(&json!({ "token": jeton, "newPassword": "encore-un-autre-mdp-12" }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "reset-password");
    assert!(row(&pool, &rt).await.2, "ligne révoquée");
    assert_eq!(refresh_raw(&app, &rt).await.status(), 401);
}

/// T-12 / T-24 (AC 6, 11) — la route `PUT /auth/password`, appelée depuis la session
/// marquée A : toutes les sessions sont révoquées (la marquée B aussi), la session
/// neuve est **ordinaire** (`now + N`, non marquée, cookie de plafond ordinaire).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn changement_de_mot_de_passe_rend_une_session_ordinaire(pool: MySqlPool) {
    create_user(&pool, "rita", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (at_a, rt_a, _, _) = login(&app, "rita", Some(true)).await;
    let (_at_b, rt_b, _, _) = login(&app, "rita", Some(true)).await;
    let resp = bearer(
        &app,
        app.client.put(app.url("/api/v1/auth/password")),
        &at_a,
    )
    .json(&json!({ "currentPassword": PASSWORD, "newPassword": "nouveau-mot-de-passe-12" }))
    .send()
    .await
    .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(
        refresh_max_age(&resp),
        Some(30 * 86_400),
        "plafond ordinaire"
    );
    let neuve = common::refresh_cookie(&resp);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["rememberDevice"], false);
    assert!(
        row(&pool, &rt_a).await.2 && row(&pool, &rt_b).await.2,
        "anciennes révoquées"
    );
    let (exp, marquee, revoquee) = row(&pool, &neuve).await;
    assert!(!marquee && !revoquee);
    assert!(exp < Utc::now().naive_utc() + TimeDelta::hours(2));
    assert!(
        claims(body["accessToken"].as_str().unwrap())
            .get("remember")
            .is_none()
    );
}

/// T-13 (AC 6) — la désactivation de l'utilisateur ferme sa session marquée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn desactivation_ferme_la_session_marquee(pool: MySqlPool) {
    let uid = create_user(&pool, "sven", Role::Comptable).await;
    create_user(&pool, "chef", Role::Admin).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt, _, _) = login(&app, "sven", Some(true)).await;
    let (admin_at, _, _, _) = login(&app, "chef", None).await;
    let resp = bearer(
        &app,
        app.client
            .put(app.url(&format!("/api/v1/users/{uid}/disable"))),
        &admin_at,
    )
    .send()
    .await
    .unwrap();
    assert!(resp.status().is_success(), "disable {}", resp.status());
    assert!(row(&pool, &rt).await.2, "ligne révoquée");
    assert_eq!(refresh_raw(&app, &rt).await.status(), 401);
}

/// T-16 (AC 6, 7) — un jeton marqué tourné, représenté hors grâce, révoque toutes les
/// sessions de l'utilisateur (marquées comprises) et écrit `auth.session_theft_detected`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn rejeu_sur_session_marquee_ferme_tout(pool: MySqlPool) {
    create_user(&pool, "tina", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (_at, rt, _, _) = login(&app, "tina", Some(true)).await;
    let (_at2, autre, _, _) = login(&app, "tina", Some(true)).await;
    let resp = refresh_raw(&app, &rt).await;
    assert_eq!(resp.status(), 200);
    let neuve = common::refresh_cookie(&resp);
    // Hors de la grâce de 30 s : l'ancien jeton a été tourné il y a une minute.
    sqlx::query(
        "UPDATE refresh_tokens SET revoked_at = NOW(3) - INTERVAL 60 SECOND WHERE token = ?",
    )
    .bind(common::independent_refresh_digest(&rt))
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(refresh_raw(&app, &rt).await.status(), 401);
    assert!(row(&pool, &neuve).await.2, "session neuve révoquée");
    assert!(row(&pool, &autre).await.2, "autre session marquée révoquée");
    assert_eq!(count_audit(&pool, "auth.session_theft_detected").await, 1);
}

/// T-17 (AC 8) — la coupure par la route : session de l'administrateur marquée
/// comprise, double coupure sans seconde entrée, table vide (version 0) comprise.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coupure_par_la_route_ferme_aussi_la_session_de_l_administrateur(pool: MySqlPool) {
    let boss = create_user(&pool, "boss", Role::Admin).await;
    create_user(&pool, "ugo", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (admin_at, admin_rt, _, _) = login(&app, "boss", Some(true)).await;
    let (_at, rt, _, _) = login(&app, "ugo", Some(true)).await;
    // Échue mais non révoquée : révoquée aussi, sans entrer dans le compte.
    let (_at3, echue, _, _) = login(&app, "ugo", Some(true)).await;
    sqlx::query("UPDATE refresh_tokens SET expires_at = ? WHERE token = ?")
        .bind(Utc::now().naive_utc() - TimeDelta::seconds(5))
        .bind(common::independent_refresh_digest(&echue))
        .execute(&pool)
        .await
        .unwrap();
    let put = |version: i64, enabled: bool| {
        let app = &app;
        let admin_at = admin_at.clone();
        async move {
            bearer(
                app,
                app.client.put(app.url("/api/v1/admin/session-settings")),
                &admin_at,
            )
            .json(&json!({ "sessionIdleMinutes": 60, "version": version, "rememberDeviceEnabled": enabled }))
            .send()
            .await
            .unwrap()
        }
    };
    let resp = put(0, false).await;
    assert_eq!(resp.status(), 200);
    let v = resp.json::<Value>().await.unwrap()["version"]
        .as_i64()
        .unwrap();
    assert!(
        row(&pool, &admin_rt).await.2,
        "session de l'administrateur fermée"
    );
    assert!(row(&pool, &rt).await.2);
    assert!(row(&pool, &echue).await.2, "échue révoquée aussi");
    let details: String = sqlx::query_scalar(
        "SELECT CAST(details_json AS CHAR) FROM audit_log WHERE action = 'admin.remember_device_disabled'",
    )
    .fetch_one(&pool)
    .await
    .unwrap();
    let details: Value = serde_json::from_str(&details).unwrap();
    assert_eq!(
        details["revoked_sessions"], 2,
        "seules les vivantes comptent"
    );
    // Couper de nouveau (valeur inchangée) : aucune seconde entrée.
    let resp = bearer(
        &app,
        app.client.put(app.url("/api/v1/admin/session-settings")),
        &forge(boss, "Admin", 600, false),
    )
    .json(&json!({ "sessionIdleMinutes": 60, "version": v, "rememberDeviceEnabled": false }))
    .send()
    .await
    .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(
        count_audit(&pool, "admin.remember_device_disabled").await,
        1
    );
}

/// T-17c (AC 8, C7, C8, M16) — atomicité de la coupure, par panne injectée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn coupure_atomique(pool: MySqlPool) {
    create_user(&pool, "adm", Role::Admin).await;
    create_user(&pool, "vera", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let (admin_at, _, _, _) = login(&app, "adm", None).await;
    let (_at, rt, _, _) = login(&app, "vera", Some(true)).await;
    let coupe = || {
        let (app, admin_at) = (&app, admin_at.clone());
        async move {
            bearer(
                app,
                app.client.put(app.url("/api/v1/admin/session-settings")),
                &admin_at,
            )
            .json(
                &json!({ "sessionIdleMinutes": 60, "version": 0, "rememberDeviceEnabled": false }),
            )
            .send()
            .await
            .unwrap()
        }
    };
    let etat = |pool: MySqlPool| async move {
        let activee: Option<bool> =
            sqlx::query_scalar("SELECT remember_device_enabled FROM _kesh_installation_settings")
                .fetch_optional(&pool)
                .await
                .unwrap();
        activee.unwrap_or(true)
    };
    // (i) panne de l'audit de la coupure.
    sqlx::raw_sql(
        "CREATE TRIGGER t2067_audit BEFORE INSERT ON audit_log FOR EACH ROW \
         BEGIN IF NEW.action = 'admin.remember_device_disabled' THEN \
         SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '2067a atomicity'; END IF; END",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(coupe().await.status(), 500);
    assert!(etat(pool.clone()).await, "interrupteur resté activé");
    assert!(!row(&pool, &rt).await.2, "session toujours vivante");
    sqlx::raw_sql("DROP TRIGGER t2067_audit")
        .execute(&pool)
        .await
        .unwrap();
    // (ii) panne de la révocation.
    sqlx::raw_sql(
        "CREATE TRIGGER t2067_rev BEFORE UPDATE ON refresh_tokens FOR EACH ROW \
         SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '2067a atomicity'",
    )
    .execute(&pool)
    .await
    .unwrap();
    assert_eq!(coupe().await.status(), 500);
    assert!(etat(pool.clone()).await, "interrupteur resté activé");
    assert_eq!(
        count_audit(&pool, "admin.remember_device_disabled").await,
        0
    );
    sqlx::raw_sql("DROP TRIGGER t2067_rev")
        .execute(&pool)
        .await
        .unwrap();
    // Sans panne, la même coupure réussit.
    assert_eq!(coupe().await.status(), 200);
    assert!(!etat(pool.clone()).await);
    assert!(row(&pool, &rt).await.2);
}

/// T-18b (AC 9, M15) — l'audit de la connexion est « au mieux » : table d'audit en
/// panne, la connexion marquée réussit et la session existe.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn echec_d_audit_ne_ferme_pas_la_connexion(pool: MySqlPool) {
    create_user(&pool, "walt", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    sqlx::raw_sql(
        "CREATE TRIGGER t2067_login BEFORE INSERT ON audit_log FOR EACH ROW \
         BEGIN IF NEW.action = 'auth.remember_device_login' THEN \
         SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = '2067a best effort'; END IF; END",
    )
    .execute(&pool)
    .await
    .unwrap();
    let (_at, rt, body, _) = login(&app, "walt", Some(true)).await;
    assert_eq!(body["rememberDevice"], true);
    assert!(row(&pool, &rt).await.1, "session marquée créée");
    assert_eq!(count_audit(&pool, "auth.remember_device_login").await, 0);
}

/// T-23 (AC 13) — `/health` : 503 et `false` quand la base ne répond pas n'est pas
/// jouable ici ; troisième cas : `SELECT 1` réussit, la lecture du réglage échoue
/// (table renommée) ⇒ 200 avec `false`, jamais 503.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn health_200_avec_false_si_la_lecture_du_reglage_echoue(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    sqlx::raw_sql("RENAME TABLE _kesh_installation_settings TO _kesh_installation_settings_x")
        .execute(&pool)
        .await
        .unwrap();
    let resp = app.client.get(app.url("/health")).send().await.unwrap();
    assert_eq!(resp.status(), 200);
    let b: Value = resp.json().await.unwrap();
    assert_eq!(b["rememberDeviceEnabled"], false);
}
