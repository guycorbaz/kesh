//! Tests d'intégration E2E pour la gestion des utilisateurs (story 1.7).
//!
//! Pattern identique à `auth_e2e.rs` : `spawn_app` sur port éphémère,
//! DB fraîche via `#[sqlx::test]`.

mod common;

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::TimeDelta;
use common::{audit_actions, audit_actor, audit_count, audit_details, create_test_company};
use kesh_api::auth::bootstrap::ensure_admin_user;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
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

fn test_config_with_min_password(min_len: u32) -> Config {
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
        min_len,
    )
}

async fn spawn_app(pool: MySqlPool) -> TestApp {
    spawn_app_with_config(pool, test_config()).await
}

async fn spawn_app_with_config(pool: MySqlPool, config: Config) -> TestApp {
    let rate_limiter = kesh_api::middleware::rate_limit::RateLimiter::new(&config);
    let i18n = std::sync::Arc::new(
        kesh_i18n::I18nBundle::load(
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    );
    let state =
        AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n.clone());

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
            Err(e) => panic!("server not ready: {e}"),
        }
    }

    TestApp {
        base_url: format!("http://{}", addr),
        client: reqwest::Client::new(),
    }
}

/// Bootstrappe l'admin puis retourne un access_token Admin.
async fn login_admin(app: &TestApp, pool: &MySqlPool) -> String {
    let config = test_config();
    create_test_company(pool).await;
    ensure_admin_user(pool, &config).await.expect("bootstrap");

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "admin", "password": TEST_ADMIN_PASSWORD}))
        .send()
        .await
        .expect("login");
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    body["accessToken"].as_str().unwrap().to_string()
}

/// Crée un utilisateur via l'API et retourne le body JSON.
async fn create_user_api(
    app: &TestApp,
    token: &str,
    username: &str,
    password: &str,
    role: &str,
) -> reqwest::Response {
    app.client
        .post(app.url("/api/v1/users"))
        .bearer_auth(token)
        .json(&json!({"username": username, "password": password, "role": role}))
        .send()
        .await
        .expect("create user")
}

/// Login avec un username/password donné.
async fn login_as(app: &TestApp, username: &str, password: &str) -> reqwest::Response {
    app.client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": username, "password": password}))
        .send()
        .await
        .expect("login")
}

// === T7.2 : Tests création ===

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_user_success(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    assert_eq!(resp.status(), 201);

    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["username"], "alice");
    assert_eq!(body["role"], "Comptable");
    assert_eq!(body["active"], true);
    assert!(body["version"].as_i64().is_some());
    assert!(body["id"].as_i64().is_some());
    // password_hash must never appear
    assert!(body.get("passwordHash").is_none());
    assert!(body.get("password_hash").is_none());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_user_invalid_role_returns_422(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(&app, &token, "bob", "secure-password-12chars", "SuperAdmin").await;
    assert_eq!(resp.status(), 422);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_user_duplicate_username_returns_409(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    assert_eq!(resp.status(), 201);

    let resp = create_user_api(
        &app,
        &token,
        "alice",
        "another-password-12ch",
        "Consultation",
    )
    .await;
    assert_eq!(resp.status(), 409);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_user_short_password_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(&app, &token, "alice", "short", "Comptable").await;
    assert_eq!(resp.status(), 400);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_user_empty_username_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(&app, &token, "", "secure-password-12chars", "Comptable").await;
    assert_eq!(resp.status(), 400);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_user_whitespace_username_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(&app, &token, "   ", "secure-password-12chars", "Comptable").await;
    assert_eq!(resp.status(), 400);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_user_non_admin_returns_403(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    // Create a Comptable user
    let resp = create_user_api(
        &app,
        &token,
        "comptable1",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    assert_eq!(resp.status(), 201);

    // Login as Comptable
    let resp = login_as(&app, "comptable1", "secure-password-12chars").await;
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    let comptable_token = body["accessToken"].as_str().unwrap();

    // Try to create user with Comptable token
    let resp = create_user_api(
        &app,
        comptable_token,
        "alice",
        "secure-password-12chars",
        "Consultation",
    )
    .await;
    assert_eq!(resp.status(), 403);
}

// === T-A5 (Story 17-4a) : Tests validation email ===

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_user_with_valid_email_persists_and_returns_it(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/users"))
        .bearer_auth(&token)
        .json(&json!({
            "username": "alice",
            "password": "secure-password-12chars",
            "role": "Comptable",
            "email": "newuser@example.com",
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["email"], "newuser@example.com");
    let id = body["id"].as_i64().unwrap();

    // Re-GET → email persisté.
    let resp = app
        .client
        .get(app.url(&format!("/api/v1/users/{}", id)))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["email"], "newuser@example.com");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_user_with_invalid_email_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = app
        .client
        .post(app.url("/api/v1/users"))
        .bearer_auth(&token)
        .json(&json!({
            "username": "alice",
            "password": "secure-password-12chars",
            "role": "Comptable",
            "email": "notanemail",
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_user_without_email_returns_null(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    // create_user_api ne renvoie pas de champ email → email = null.
    let resp = create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    assert_eq!(resp.status(), 201);
    let body: Value = resp.json().await.unwrap();
    assert!(body["email"].is_null());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn create_user_with_too_long_email_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let long_email = format!("{}@example.com", "a".repeat(260));
    let resp = app
        .client
        .post(app.url("/api/v1/users"))
        .bearer_auth(&token)
        .json(&json!({
            "username": "alice",
            "password": "secure-password-12chars",
            "role": "Comptable",
            "email": long_email,
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_user_can_set_email(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();
    let version = user["version"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", id)))
        .bearer_auth(&token)
        .json(&json!({
            "role": "Comptable",
            "active": true,
            "version": version,
            "email": "alice@example.com",
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["email"], "alice@example.com");
}

// === T7.3 : Tests modification ===

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_user_change_role(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();
    let version = user["version"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", id)))
        .bearer_auth(&token)
        .json(&json!({"role": "Consultation", "active": true, "version": version}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["role"], "Consultation");
    assert!(body["version"].as_i64().unwrap() > version);

    // Story 25-1b (AC 1) — le changement de RÔLE porte son propre libellé.
    // ⚠️ Ce n'est pas du zèle : le réviseur cherche « qui a donné le droit
    // d'écrire dans les livres ? », et noyer une promotion parmi les activations
    // la rendrait introuvable. Même motif que `books.unlocked` / `books.restored`.
    let actions = audit_actions(&pool, "user", id).await;
    assert_eq!(
        actions,
        vec!["user.created".to_string(), "user.role_changed".to_string()],
        "la création puis le changement de rôle, chacun sous son libellé"
    );

    // Le détail porte l'AVANT et l'APRÈS : une trace qui ne dit pas d'où l'on
    // vient ne répond pas à « qui a donné ce droit ».
    let details = audit_details(&pool, "user", id, "user.role_changed")
        .await
        .expect("le changement de rôle porte un détail");
    assert_eq!(details["before"]["role"], "Comptable");
    assert_eq!(details["after"]["role"], "Consultation");

    // L'acteur est l'administrateur, la cible est l'utilisateur modifié.
    let (actor_type, api_key_id, actor_user_id, actor_label) =
        audit_actor(&pool, "user", id, "user.role_changed").await;
    assert_eq!(actor_type, "user");
    assert_eq!(
        api_key_id, None,
        "route admin : un jeton d'API n'y passe pas"
    );
    assert_ne!(actor_user_id, id, "l'acteur n'est pas la cible");
    assert!(!actor_label.is_empty(), "actor_label nomme l'acteur");
}

/// Story 25-1b (AC 1) — ⛔ **l'effacement de l'e-mail PAR OMISSION est tracé.**
///
/// Cette route est un *remplacement* : un champ absent vaut `null` et efface.
/// Un administrateur qui PUT pour changer un rôle sans renvoyer l'e-mail détruit
/// le canal de recouvrement du compte. Sans la clé `email_present`, la trace
/// dirait `before == after` — indiscernable du no-op.
///
/// *Relevé en passe 2 de revue de code : le principe était écrit pour
/// `companies` et n'avait pas été propagé ici.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_user_traces_the_email_erased_by_omission(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(&app, &token, "dave", "secure-password-12chars", "Comptable").await;
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();

    // On pose un e-mail.
    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", id)))
        .bearer_auth(&token)
        .json(&json!({
            "role": "Comptable",
            "active": true,
            "email": "dave@example.test",
            "version": user["version"].as_i64().unwrap(),
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let posed: Value = resp.json().await.unwrap();
    assert_eq!(posed["email"], "dave@example.test", "montage");

    // Puis on change SEULEMENT le rôle, sans renvoyer l'e-mail : il est effacé.
    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", id)))
        .bearer_auth(&token)
        .json(&json!({
            "role": "Consultation",
            "active": true,
            "version": posed["version"].as_i64().unwrap(),
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let after: Value = resp.json().await.unwrap();
    assert!(
        after["email"].is_null(),
        "l'omission a bien effacé l'e-mail — c'est la sémantique de la route"
    );

    // ⛔ Et la trace le DIT.
    let details = audit_details(&pool, "user", id, "user.role_changed")
        .await
        .expect("détails présents");
    assert_eq!(
        details["before"]["email"], "dave@example.test",
        "avant : le journal NOMME l'adresse perdue"
    );
    assert!(
        details["after"]["email"].is_null(),
        "après : il n'en a plus — et le journal le prouve"
    );
}

/// Story 25-1b (AC 1) — ⛔ **le REMPLACEMENT d'e-mail est tracé, pas seulement
/// son effacement.**
///
/// Un booléen de présence ne montrerait que la destruction du canal de
/// recouvrement ; sa **redirection** vers une autre adresse écrirait
/// `true → true`, indiscernable d'un PUT qui n'y touche pas. Les deux gestes
/// comptent, et le second n'est pas le moins grave.
///
/// *Relevé en passe 3 de revue de code : le correctif de la passe 2 traçait la
/// présence, non la valeur.*
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_user_traces_the_email_replaced_by_another(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(&app, &token, "erin", "secure-password-12chars", "Comptable").await;
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", id)))
        .bearer_auth(&token)
        .json(&json!({
            "role": "Comptable",
            "active": true,
            "email": "erin@example.test",
            "version": user["version"].as_i64().unwrap(),
        }))
        .send()
        .await
        .unwrap();
    let posed: Value = resp.json().await.unwrap();

    // Le rôle change ET l'adresse est REDIRIGÉE vers une autre.
    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", id)))
        .bearer_auth(&token)
        .json(&json!({
            "role": "Consultation",
            "active": true,
            "email": "pirate@example.test",
            "version": posed["version"].as_i64().unwrap(),
        }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    let details = audit_details(&pool, "user", id, "user.role_changed")
        .await
        .expect("détails présents");
    assert_eq!(
        details["before"]["email"], "erin@example.test",
        "l'adresse d'origine est nommée"
    );
    assert_eq!(
        details["after"]["email"], "pirate@example.test",
        "⛔ la redirection est VISIBLE — un booléen de présence aurait écrit \
         `true → true` et n'aurait rien montré"
    );
}

/// Story 25-1b (AC 1, 8) — un PUT qui ne change RIEN n'écrit aucune trace.
///
/// ⚠️ C'est la garde la plus facile à omettre et la plus trompeuse quand elle
/// manque : le repository court-circuite le no-op sans incrémenter `version`,
/// et sans cette garde le journal affirmerait un changement qui n'a pas eu lieu.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_user_no_op_writes_no_audit(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(&app, &token, "bob", "secure-password-12chars", "Comptable").await;
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();
    let version = user["version"].as_i64().unwrap();

    let before = audit_count(&pool).await;

    // Mêmes valeurs qu'à la création : rien ne change.
    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", id)))
        .bearer_auth(&token)
        .json(&json!({"role": "Comptable", "active": true, "version": version}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "le no-op reste un succès HTTP");

    assert_eq!(
        audit_count(&pool).await,
        before,
        "aucune trace : rien n'a changé"
    );
    assert_eq!(
        audit_actions(&pool, "user", id).await,
        vec!["user.created".to_string()],
        "seule la création figure à la piste"
    );
}

/// Story 25-1b (AC 1, 10) — la réinitialisation par un administrateur est
/// tracée, et ne journalise NI mot de passe NI hachage.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reset_password_writes_audit_without_any_secret(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(
        &app,
        &token,
        "carol",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}/reset-password", id)))
        .bearer_auth(&token)
        .json(&json!({"newPassword": "brand-new-password-12"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    let actions = audit_actions(&pool, "user", id).await;
    assert!(
        actions.contains(&"user.password_reset".to_string()),
        "la réinitialisation laisse une trace, actions = {actions:?}"
    );

    // `details_json` est délibérément NULL : l'acteur et la cible disent tout,
    // et le moindre détail ici serait une occasion de fuite.
    assert_eq!(
        audit_details(&pool, "user", id, "user.password_reset").await,
        None,
        "aucun détail — ni mot de passe, ni hachage, ni longueur"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_user_reactivate(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    // Create + disable
    let resp = create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}/disable", id)))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let disabled: Value = resp.json().await.unwrap();
    let version = disabled["version"].as_i64().unwrap();

    // Reactivate via update
    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", id)))
        .bearer_auth(&token)
        .json(&json!({"role": "Comptable", "active": true, "version": version}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["active"], true);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_user_version_conflict_returns_409(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();

    // Use wrong version
    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", id)))
        .bearer_auth(&token)
        .json(&json!({"role": "Consultation", "active": true, "version": 999}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 409);
}

// === P2 : Tests guards update_user (self-disable, last-admin, demotion) ===

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_user_self_disable_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    // Get admin's own ID
    let resp = app
        .client
        .get(app.url("/api/v1/users?limit=1"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    let list: Value = resp.json().await.unwrap();
    let admin_id = list["items"][0]["id"].as_i64().unwrap();
    let version = list["items"][0]["version"].as_i64().unwrap();

    // Try to deactivate self via PUT /users/:id
    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", admin_id)))
        .bearer_auth(&token)
        .json(&json!({"role": "Admin", "active": false, "version": version}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "CANNOT_DISABLE_SELF");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_user_deactivate_last_admin_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    // Create a second admin, then get their ID
    let resp = create_user_api(&app, &token, "admin2", "secure-password-12chars", "Admin").await;
    let admin2: Value = resp.json().await.unwrap();
    let admin2_id = admin2["id"].as_i64().unwrap();

    // Login as admin2
    let resp = login_as(&app, "admin2", "secure-password-12chars").await;
    let body: Value = resp.json().await.unwrap();
    let admin2_token = body["accessToken"].as_str().unwrap().to_string();

    // Disable admin2 via /disable first (leaves only original admin)
    app.client
        .put(app.url(&format!("/api/v1/users/{}/disable", admin2_id)))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();

    // admin2's stale JWT: try to deactivate original admin via PUT /users/:id
    let resp = app
        .client
        .get(app.url("/api/v1/users?limit=10"))
        .bearer_auth(&admin2_token)
        .send()
        .await
        .unwrap();
    let list: Value = resp.json().await.unwrap();
    let admin1 = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["username"] == "admin")
        .unwrap();
    let admin1_id = admin1["id"].as_i64().unwrap();
    let admin1_version = admin1["version"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", admin1_id)))
        .bearer_auth(&admin2_token)
        .json(&json!({"role": "Admin", "active": false, "version": admin1_version}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "CANNOT_DISABLE_LAST_ADMIN");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_user_demote_last_admin_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    // Create a second admin
    let resp = create_user_api(&app, &token, "admin2", "secure-password-12chars", "Admin").await;
    let admin2: Value = resp.json().await.unwrap();
    let admin2_id = admin2["id"].as_i64().unwrap();
    let admin2_version = admin2["version"].as_i64().unwrap();

    // Demote admin2 to Comptable (OK — original admin is still Admin)
    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", admin2_id)))
        .bearer_auth(&token)
        .json(&json!({"role": "Comptable", "active": true, "version": admin2_version}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Now try to demote the last admin (original) — should fail
    let resp = app
        .client
        .get(app.url("/api/v1/users?limit=10"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    let list: Value = resp.json().await.unwrap();
    let admin1 = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["username"] == "admin")
        .unwrap();
    let admin1_id = admin1["id"].as_i64().unwrap();
    let admin1_version = admin1["version"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", admin1_id)))
        .bearer_auth(&token)
        .json(&json!({"role": "Comptable", "active": true, "version": admin1_version}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "CANNOT_DISABLE_LAST_ADMIN");
}

// === P3 : Test session revocation via update_user deactivation ===

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_user_deactivate_revokes_sessions(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    // Create user and get their refresh token
    create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let resp = login_as(&app, "alice", "secure-password-12chars").await;
    // Story 113-2 (#2070) : le jeton de renouvellement se lit dans le cookie.
    let alice_refresh = common::refresh_cookie(&resp);

    // Get alice's data
    let resp = app
        .client
        .get(app.url("/api/v1/users?limit=10"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    let list: Value = resp.json().await.unwrap();
    let alice = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["username"] == "alice")
        .unwrap();
    let alice_id = alice["id"].as_i64().unwrap();
    let alice_version = alice["version"].as_i64().unwrap();

    // Deactivate alice via PUT /users/:id (not /disable)
    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", alice_id)))
        .bearer_auth(&token)
        .json(&json!({"role": "Comptable", "active": false, "version": alice_version}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Alice's refresh token should be revoked
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": alice_refresh}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
}

// === T7.4 : Tests liste ===

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn list_users_paginated(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    // Create 2 users (admin already exists = 3 total)
    create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    create_user_api(
        &app,
        &token,
        "bob",
        "secure-password-12chars",
        "Consultation",
    )
    .await;

    let resp = app
        .client
        .get(app.url("/api/v1/users?limit=10&offset=0"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["total"], 3);
    assert_eq!(body["items"].as_array().unwrap().len(), 3);
    assert_eq!(body["offset"], 0);
    assert_eq!(body["limit"], 10);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn list_users_non_admin_returns_403(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    create_user_api(
        &app,
        &token,
        "comptable1",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let resp = login_as(&app, "comptable1", "secure-password-12chars").await;
    let body: Value = resp.json().await.unwrap();
    let comptable_token = body["accessToken"].as_str().unwrap();

    let resp = app
        .client
        .get(app.url("/api/v1/users"))
        .bearer_auth(comptable_token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

// === T7.5 : Tests détail ===

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_user_success(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();

    let resp = app
        .client
        .get(app.url(&format!("/api/v1/users/{}", id)))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["username"], "alice");
    assert!(body.get("passwordHash").is_none());
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_user_not_found_returns_404(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = app
        .client
        .get(app.url("/api/v1/users/99999"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 404);
}

// === T7.6 : Tests désactivation ===

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn disable_user_success(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}/disable", id)))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["active"], false);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn disable_user_self_disable_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    // Get admin user ID (the one we logged in as)
    let resp = app
        .client
        .get(app.url("/api/v1/users?limit=1&offset=0"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let admin_id = body["items"][0]["id"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}/disable", admin_id)))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "CANNOT_DISABLE_SELF");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn disable_last_admin_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let admin1_token = login_admin(&app, &pool).await;

    // Create admin2 and get their JWT
    let resp = create_user_api(
        &app,
        &admin1_token,
        "admin2",
        "secure-password-12chars",
        "Admin",
    )
    .await;
    assert_eq!(resp.status(), 201);
    let admin2: Value = resp.json().await.unwrap();
    let admin2_id = admin2["id"].as_i64().unwrap();
    let admin2_version = admin2["version"].as_i64().unwrap();

    let resp = login_as(&app, "admin2", "secure-password-12chars").await;
    let body: Value = resp.json().await.unwrap();
    let admin2_token = body["accessToken"].as_str().unwrap().to_string();

    // admin1 demotes admin2 to Comptable (admin2's JWT still says Admin)
    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}", admin2_id)))
        .bearer_auth(&admin1_token)
        .json(&json!({"role": "Comptable", "active": true, "version": admin2_version}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);

    // Now only admin1 is Admin (count_active_by_role = 1).
    // admin2 uses their stale JWT (still says Admin) to try to disable admin1.
    let resp = app
        .client
        .get(app.url("/api/v1/users?limit=10&offset=0"))
        .bearer_auth(&admin2_token)
        .send()
        .await
        .unwrap();
    let list: Value = resp.json().await.unwrap();
    let admin1_id = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["username"] == "admin")
        .unwrap()["id"]
        .as_i64()
        .unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}/disable", admin1_id)))
        .bearer_auth(&admin2_token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "CANNOT_DISABLE_LAST_ADMIN");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn disable_user_login_impossible_after(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    // Create + disable
    let resp = create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();

    app.client
        .put(app.url(&format!("/api/v1/users/{}/disable", id)))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();

    // Login as disabled user should fail
    let resp = login_as(&app, "alice", "secure-password-12chars").await;
    assert_eq!(resp.status(), 401);
}

// === T7.7 : Tests reset password ===

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reset_password_success(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();
    let version_before = user["version"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}/reset-password", id)))
        .bearer_auth(&token)
        .json(&json!({"newPassword": "new-secure-password-12"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert!(body["version"].as_i64().unwrap() > version_before);

    // Login with new password should succeed
    let resp = login_as(&app, "alice", "new-secure-password-12").await;
    assert_eq!(resp.status(), 200);

    // Login with old password should fail
    let resp = login_as(&app, "alice", "secure-password-12chars").await;
    assert_eq!(resp.status(), 401);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reset_password_short_returns_400(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    let resp = create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}/reset-password", id)))
        .bearer_auth(&token)
        .json(&json!({"newPassword": "short"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reset_password_non_admin_returns_403(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    create_user_api(
        &app,
        &token,
        "comptable1",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let resp = login_as(&app, "comptable1", "secure-password-12chars").await;
    let body: Value = resp.json().await.unwrap();
    let comptable_token = body["accessToken"].as_str().unwrap();

    let resp = app
        .client
        .put(app.url("/api/v1/users/1/reset-password"))
        .bearer_auth(comptable_token)
        .json(&json!({"newPassword": "new-secure-password-12"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

// === F6 : Tests 403 manquants (update, disable, get non-admin) ===

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn update_user_non_admin_returns_403(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    create_user_api(
        &app,
        &token,
        "comptable1",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let resp = login_as(&app, "comptable1", "secure-password-12chars").await;
    let body: Value = resp.json().await.unwrap();
    let comptable_token = body["accessToken"].as_str().unwrap();

    let resp = app
        .client
        .put(app.url("/api/v1/users/1"))
        .bearer_auth(comptable_token)
        .json(&json!({"role": "Admin", "active": true, "version": 1}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn disable_user_non_admin_returns_403(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    create_user_api(
        &app,
        &token,
        "comptable1",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let resp = login_as(&app, "comptable1", "secure-password-12chars").await;
    let body: Value = resp.json().await.unwrap();
    let comptable_token = body["accessToken"].as_str().unwrap();

    let resp = app
        .client
        .put(app.url("/api/v1/users/1/disable"))
        .bearer_auth(comptable_token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn get_user_non_admin_returns_403(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    create_user_api(
        &app,
        &token,
        "comptable1",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let resp = login_as(&app, "comptable1", "secure-password-12chars").await;
    let body: Value = resp.json().await.unwrap();
    let comptable_token = body["accessToken"].as_str().unwrap();

    let resp = app
        .client
        .get(app.url("/api/v1/users/1"))
        .bearer_auth(comptable_token)
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 403);
}

// === F7 : Test sessions invalidées après reset_password ===

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reset_password_revokes_sessions(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;

    // Create user and get their refresh_token
    create_user_api(
        &app,
        &token,
        "alice",
        "secure-password-12chars",
        "Comptable",
    )
    .await;
    let resp = login_as(&app, "alice", "secure-password-12chars").await;
    // Story 113-2 (#2070) : le jeton de renouvellement se lit dans le cookie.
    let alice_refresh = common::refresh_cookie(&resp);

    // Get alice's ID
    let resp = app
        .client
        .get(app.url("/api/v1/users?limit=10&offset=0"))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    let list: Value = resp.json().await.unwrap();
    let alice_id = list["items"]
        .as_array()
        .unwrap()
        .iter()
        .find(|u| u["username"] == "alice")
        .unwrap()["id"]
        .as_i64()
        .unwrap();

    // Admin resets alice's password
    app.client
        .put(app.url(&format!("/api/v1/users/{}/reset-password", alice_id)))
        .bearer_auth(&token)
        .json(&json!({"newPassword": "new-secure-password-12"}))
        .send()
        .await
        .unwrap();

    // Alice's old refresh token should be revoked
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .json(&json!({"refreshToken": alice_refresh}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 401);
}

// === T7.8 : Test politique configurable ===

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn configurable_password_policy(pool: MySqlPool) {
    let config = test_config_with_min_password(20);
    // Bootstrap with standard config (admin password fits default min_length=12)
    let bootstrap_config = test_config();
    create_test_company(&pool).await;
    ensure_admin_user(&pool, &bootstrap_config).await.unwrap();

    let app = spawn_app_with_config(pool.clone(), config).await;

    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": "admin", "password": TEST_ADMIN_PASSWORD}))
        .send()
        .await
        .unwrap();
    let body: Value = resp.json().await.unwrap();
    let token = body["accessToken"].as_str().unwrap();

    // Create with 15-char password should fail (min is 20)
    let resp = create_user_api(&app, token, "alice", "fifteen-chars!!", "Comptable").await;
    assert_eq!(resp.status(), 400);

    // Reset with 15-char password should also fail
    // First create a user with a long enough password
    let resp = create_user_api(&app, token, "bob", "twenty-char-password!!", "Comptable").await;
    assert_eq!(resp.status(), 201);
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{}/reset-password", id)))
        .bearer_auth(token)
        .json(&json!({"newPassword": "fifteen-chars!!"}))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);

    // Change password with 15-char password should also fail
    let resp = login_as(&app, "bob", "twenty-char-password!!").await;
    let body: Value = resp.json().await.unwrap();
    let bob_token = body["accessToken"].as_str().unwrap();

    let resp = app
        .client
        .put(app.url("/api/v1/auth/password"))
        .bearer_auth(bob_token)
        .json(
            &json!({"currentPassword": "twenty-char-password!!", "newPassword": "fifteen-chars!!"}),
        )
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
}

// === Story 113-3 (#958) — désactivation et réinitialisation, d'un bloc ===

const MDP_CIBLE: &str = "secure-password-12chars";
const MDP_NOUVEAU_CIBLE: &str = "brand-new-password-12";

/// Un utilisateur `alice` connecté : `(id, version, jeton de renouvellement)`.
async fn cible_connectee(app: &TestApp, token: &str) -> (i64, i64, String) {
    let resp = create_user_api(app, token, "alice", MDP_CIBLE, "Comptable").await;
    assert_eq!(resp.status(), 201, "création");
    let user: Value = resp.json().await.unwrap();
    let id = user["id"].as_i64().unwrap();
    let version = user["version"].as_i64().unwrap();
    let resp = login_as(app, "alice", MDP_CIBLE).await;
    assert_eq!(resp.status(), 200, "connexion de la cible");
    (id, version, common::refresh_cookie(&resp))
}

/// La session `jeton` se renouvelle-t-elle encore (cookie) ?
///
/// Le renouvellement fait tourner le jeton : l'appel consomme `jeton`, et un
/// second appel sur le même jeton rendrait `false`. Un appel par jeton.
async fn renouvelable(app: &TestApp, jeton: &str) -> bool {
    let resp = app
        .client
        .post(app.url("/api/v1/auth/refresh"))
        .header("Cookie", format!("kesh_refresh_token={jeton}"))
        .send()
        .await
        .unwrap();
    resp.status() == 200
}

async fn est_actif(pool: &MySqlPool, id: i64) -> bool {
    sqlx::query_scalar("SELECT active FROM users WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Après la panne : compte actif, aucune entrée `action`, session renouvelable.
async fn desactivation_sans_effet(
    app: &TestApp,
    pool: &MySqlPool,
    id: i64,
    jeton: &str,
    action: &str,
) {
    assert!(est_actif(pool, id).await, "le compte reste actif");
    let actions = audit_actions(pool, "user", id).await;
    assert!(
        !actions.iter().any(|a| a == action),
        "aucune entrée {action}, actions = {actions:?}"
    );
    assert!(
        renouvelable(app, jeton).await,
        "la session visée se renouvelle encore"
    );
}

/// Désactivation par `PUT /users/{id}` (`active: false`) : la fermeture des
/// sessions échoue ⇒ 500, et rien n'a changé.
/// Mutation tuée : fermeture des sessions placée après le `commit`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn desactivation_par_modification_inchangee_si_la_revocation_echoue(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;
    let (id, version, jeton) = cible_connectee(&app, &token).await;
    common::panne_de_base::poser(
        &pool,
        "UPDATE",
        "refresh_tokens",
        "revoked_reason",
        "'admin_disable'",
    )
    .await;

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{id}")))
        .bearer_auth(&token)
        .json(&json!({"role": "Comptable", "active": false, "version": version}))
        .send()
        .await
        .unwrap();
    common::panne_de_base::assert_500_sans_fuite(resp).await;

    common::panne_de_base::retirer(&pool).await;
    desactivation_sans_effet(&app, &pool, id, &jeton, "user.updated").await;
}

/// Désactivation par `PUT /users/{id}/disable` : la fermeture des sessions
/// échoue ⇒ 500, et rien n'a changé.
/// Mutation tuée : fermeture des sessions placée après le `commit`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn desactivation_inchangee_si_la_revocation_echoue(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;
    let (id, _, jeton) = cible_connectee(&app, &token).await;
    common::panne_de_base::poser(
        &pool,
        "UPDATE",
        "refresh_tokens",
        "revoked_reason",
        "'admin_disable'",
    )
    .await;

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{id}/disable")))
        .bearer_auth(&token)
        .send()
        .await
        .unwrap();
    common::panne_de_base::assert_500_sans_fuite(resp).await;

    common::panne_de_base::retirer(&pool).await;
    desactivation_sans_effet(&app, &pool, id, &jeton, "user.disabled").await;
}

/// Réinitialisation par l'administrateur : la fermeture des sessions échoue
/// ⇒ 500, et rien n'a changé (ancien mot de passe valable, nouveau non).
/// Mutation tuée : fermeture des sessions placée après le `commit`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn reinitialisation_admin_inchangee_si_la_revocation_echoue(pool: MySqlPool) {
    let app = spawn_app(pool.clone()).await;
    let token = login_admin(&app, &pool).await;
    let (id, _, jeton) = cible_connectee(&app, &token).await;
    common::panne_de_base::poser(
        &pool,
        "UPDATE",
        "refresh_tokens",
        "revoked_reason",
        "'password_change'",
    )
    .await;

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/users/{id}/reset-password")))
        .bearer_auth(&token)
        .json(&json!({"newPassword": MDP_NOUVEAU_CIBLE}))
        .send()
        .await
        .unwrap();
    common::panne_de_base::assert_500_sans_fuite(resp).await;

    common::panne_de_base::retirer(&pool).await;
    let actions = audit_actions(&pool, "user", id).await;
    assert!(
        !actions.iter().any(|a| a == "user.password_reset"),
        "aucune entrée user.password_reset, actions = {actions:?}"
    );
    assert!(
        renouvelable(&app, &jeton).await,
        "la session visée se renouvelle encore"
    );
    assert_eq!(
        login_as(&app, "alice", MDP_CIBLE).await.status(),
        200,
        "l'ancien vaut"
    );
    assert_eq!(
        login_as(&app, "alice", MDP_NOUVEAU_CIBLE).await.status(),
        401,
        "le nouveau ne vaut pas"
    );
}
