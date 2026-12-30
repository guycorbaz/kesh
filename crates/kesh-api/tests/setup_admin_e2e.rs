//! Tests d'intégration `POST /api/v1/setup/admin` (Story v011-5).
//!
//! Couvre :
//! - Happy path : DB vide + 1 stub company → 200 + Set-Cookie + flag mémoire `users_exist=true`.
//! - 410 SETUP_ALREADY_COMPLETE : second appel après création réussie.
//! - 423 SETUP_REQUIRED : `GET /api/v1/auth/me` retourne 423 quand `users_exist=false`.
//! - Validation : password < 12 chars → 400 VALIDATION_ERROR.

use std::net::SocketAddr;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use chrono::TimeDelta;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::test_fixtures::{seed_stub_company_only, truncate_all};
use serde_json::{Value, json};
use sqlx::MySqlPool;

mod common;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

struct TestApp {
    base_url: String,
    client: reqwest::Client,
    users_exist: Arc<AtomicBool>,
}

impl TestApp {
    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }
}

fn test_config_with_max_attempts(max_attempts: u32) -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        "test-admin-password-12chars".to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        max_attempts,
        TimeDelta::minutes(30),
        12,
    )
}

fn test_config() -> Config {
    // Rate-limit large pour ne pas interférer avec les tests (5 dans la matrice
    // réelle, mais notre suite a besoin de plusieurs POSTs sans déclencher le bloc).
    test_config_with_max_attempts(100)
}

async fn spawn_app(pool: MySqlPool, users_exist_initial: bool) -> TestApp {
    spawn_app_with_config(pool, users_exist_initial, test_config()).await
}

async fn spawn_app_with_config(
    pool: MySqlPool,
    users_exist_initial: bool,
    config: Config,
) -> TestApp {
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

    let users_exist = Arc::new(AtomicBool::new(users_exist_initial));

    let state = AppState {
        pool,
        rate_limiter_password_change: Arc::new(kesh_api::middleware::rate_limit::RateLimiter::new(
            &config,
        )),
        config: Arc::new(config),
        rate_limiter: Arc::new(rate_limiter),
        // Story 17-4c — littéral-exception (E2E setup) : limiter recovery.
        rate_limiter_recovery: Arc::new(kesh_api::build_recovery_rate_limiter()),
        i18n,
        users_exist: users_exist.clone(),
        // Story 17-4b — littéral-exception (users_exist variable) : mailer no-op.
        mailer: Arc::new(kesh_api::mail::NoopMailer),
        // Story 20-3b1 — champs hors scope setup (défauts).
        rate_limiter_send_email: Arc::new(kesh_api::build_send_email_rate_limiter()),
        rate_limiter_email_test: Arc::new(kesh_api::build_email_test_rate_limiter()),
        smtp_ready: false,
        test_mock_mailer: None,
        backup_lock: Arc::new(tokio::sync::Mutex::new(())),
        horloge: kesh_api::horloge::horloge_de_test(),
        // Story 37-2 — source factice, comme `new_for_tests`.
        rate_source: Arc::new(kesh_api::exchange_rates::MockRateSource::new()),
        rate_fetch_lock: Arc::new(tokio::sync::Mutex::new(())),
        rate_fetch_memo: Arc::default(),
        rate_login_trigger: Arc::new(std::sync::Mutex::new(Some(std::time::Instant::now()))),
        test_rate_source: None,
        provider_downloads: Default::default(),
    };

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

    let client = reqwest::Client::builder()
        .cookie_store(true)
        .build()
        .expect("client");

    TestApp {
        base_url: format!("http://{}", addr),
        client,
        users_exist,
    }
}

/// AC #11 — Happy path : DB vide (1 stub company seedée) + users_exist=false →
/// POST /setup/admin retourne 200 + Set-Cookie HttpOnly + flag bascule true.
/// Le nombre de traces de création d'utilisateur — Story 25-1b.
///
/// ⚠️ Le comptage est **filtré sur l'action**, jamais absolu — sauf là où le test
/// a fait `truncate_all` et n'exerce aucune route tracée : l'absolu y est alors
/// exact et c'est la forme la plus forte. *Cette distinction a été prise en
/// défaut cinq fois sur cette story.*
async fn user_created_traces(pool: &MySqlPool) -> i64 {
    sqlx::query_scalar("SELECT COUNT(*) FROM audit_log WHERE action = 'user.created'")
        .fetch_one(pool)
        .await
        .expect("comptage des traces de création")
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn setup_admin_happy_path_returns_200_and_cookies(pool: MySqlPool) {
    truncate_all(&pool).await.expect("truncate");
    seed_stub_company_only(&pool).await.expect("seed stub");

    let app = spawn_app(pool.clone(), false).await;
    // État initial : users_exist=false (pas d'admin).
    assert!(!app.users_exist.load(Ordering::Acquire));

    let res = app
        .client
        .post(app.url("/api/v1/setup/admin"))
        .json(&json!({
            "username": "first-admin",
            "password": "first-admin-password-secure-12",
        }))
        .send()
        .await
        .expect("setup POST");

    assert_eq!(res.status(), 200, "happy path → 200");

    // Vérifier Set-Cookie HttpOnly access + refresh.
    let cookies: Vec<_> = res.headers().get_all("set-cookie").iter().collect();
    let cookie_str: String = cookies
        .iter()
        .map(|h| h.to_str().unwrap_or(""))
        .collect::<Vec<_>>()
        .join(" | ");
    assert!(
        cookie_str.contains("kesh_access_token"),
        "should set kesh_access_token cookie: {cookie_str}"
    );
    assert!(
        cookie_str.contains("kesh_refresh_token"),
        "should set kesh_refresh_token cookie"
    );
    assert!(cookie_str.contains("HttpOnly"), "cookies must be HttpOnly");

    let body: Value = res.json().await.expect("body json");
    assert_eq!(body["username"], "first-admin");
    assert_eq!(body["role"], "Admin");
    // Story 113-2 (#2070, AC3 ; mutation M3) : le jeton de renouvellement ne
    // voyage que par le cookie posé ci-dessus, jamais dans le corps.
    common::assert_no_refresh_in_body(&body, "setup/admin");
    assert!(body["accessToken"].is_string(), "accessToken reste rendu");

    // Flag mémoire users_exist basculé à true post-INSERT.
    assert!(
        app.users_exist.load(Ordering::Acquire),
        "users_exist should be true after successful setup"
    );

    // Vérifier DB : 1 admin créé attaché à la company stub.
    let user_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .expect("count");
    assert_eq!(user_count, 1);

    // Story 25-1b (AC 6) — la création du TOUT PREMIER administrateur laisse une
    // trace, et l'acteur y est la cible : la route est publique, il n'existe ni
    // `CurrentUser` ni jeton ni identité antérieure.
    let admin_id: i64 = sqlx::query_scalar("SELECT id FROM users LIMIT 1")
        .fetch_one(&pool)
        .await
        .expect("id du premier admin");
    let row: (String, Option<i64>, i64, String, Option<Vec<u8>>) = sqlx::query_as(
        "SELECT actor_type, actor_api_key_id, user_id, actor_label, details_json          FROM audit_log WHERE entity_type = 'user' AND action = 'user.created'",
    )
    .fetch_one(&pool)
    .await
    .expect("une trace de création du premier admin");
    assert_eq!(row.0, "user");
    assert_eq!(row.1, None, "pré-authentification : aucun jeton d'API");
    assert_eq!(row.2, admin_id, "l'acteur EST la cible");
    assert_eq!(
        row.3, "first-admin",
        "actor_label est renseigné par le sous-SELECT — la preuve que l'audit          vient APRÈS l'INSERT et dans la MÊME transaction"
    );
    let details: Value =
        serde_json::from_slice(&row.4.expect("détails présents")).expect("json valide");
    assert_eq!(
        details["first_admin"], true,
        "le geste fondateur se distingue d'une création ordinaire"
    );
}

/// AC #10 — Deuxième appel → 410 SETUP_ALREADY_COMPLETE.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn setup_admin_returns_410_when_user_already_exists(pool: MySqlPool) {
    truncate_all(&pool).await.expect("truncate");
    seed_stub_company_only(&pool).await.expect("seed stub");

    let app = spawn_app(pool.clone(), false).await;

    // 1er POST (happy path).
    let res = app
        .client
        .post(app.url("/api/v1/setup/admin"))
        .json(&json!({
            "username": "admin",
            "password": "first-admin-password-secure-12",
        }))
        .send()
        .await
        .expect("first POST");
    assert_eq!(res.status(), 200);

    // Story 25-1b — la mesure se prend AUTOUR du refus : le premier POST a
    // légitimement tracé. *Un absolu aurait mesuré autre chose que le refus.*
    let traces_avant_refus = user_created_traces(&pool).await;
    assert_eq!(
        traces_avant_refus, 1,
        "le premier setup a tracé sa création — c'est la référence"
    );

    // 2e POST → 410.
    let res2 = app
        .client
        .post(app.url("/api/v1/setup/admin"))
        .json(&json!({
            "username": "attacker",
            "password": "attacker-tries-too-late-456",
        }))
        .send()
        .await
        .expect("second POST");
    assert_eq!(res2.status(), 410, "second setup → 410 Gone");

    let body: Value = res2.json().await.expect("body");
    assert_eq!(body["error"]["code"], "SETUP_ALREADY_COMPLETE");

    // Pas de 2e user créé.
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .expect("count");
    assert_eq!(count, 1, "no second admin created");

    // Story 25-1b (AC 6, 9) — le refus n'ajoute AUCUNE trace.
    //
    // ⚠️ **La garantie ici est un `if`, PAS le rollback**, et l'écrire de travers
    // serait s'appuyer sur un mécanisme qui n'opère pas : le chemin 410 est un
    // `if user_count > 0` situé AVANT `create_in_tx` et avant l'audit, si bien
    // que ni l'un ni l'autre n'a lieu. Le rollback ne relâche que le verrou
    // sentinelle. *(La première rédaction attribuait ce silence au rollback —
    // relevé en passe 2, dans le fichier même où le test voisin interdit cette
    // faute.)*
    let traces_apres_refus = user_created_traces(&pool).await;
    assert_eq!(
        traces_apres_refus, traces_avant_refus,
        "le 410 n'ajoute rien : le code n'atteint jamais l'audit"
    );
}

/// AC #13 — Route protégée + `users_exist=false` → 423 SETUP_REQUIRED.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn protected_route_returns_423_when_users_empty(pool: MySqlPool) {
    truncate_all(&pool).await.expect("truncate");
    seed_stub_company_only(&pool).await.expect("seed stub");

    let app = spawn_app(pool, false).await;

    let res = app
        .client
        .get(app.url("/api/v1/auth/me"))
        .send()
        .await
        .expect("GET /me");
    assert_eq!(res.status(), 423, "protected route + no users → 423");

    let body: Value = res.json().await.expect("body");
    assert_eq!(body["error"]["code"], "SETUP_REQUIRED");
}

/// AC #9 — Validation : password < 12 chars → 400 VALIDATION_ERROR.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn setup_admin_returns_400_on_weak_password(pool: MySqlPool) {
    truncate_all(&pool).await.expect("truncate");
    seed_stub_company_only(&pool).await.expect("seed stub");

    let app = spawn_app(pool.clone(), false).await;

    let res = app
        .client
        .post(app.url("/api/v1/setup/admin"))
        .json(&json!({
            "username": "admin",
            "password": "tooshort",
        }))
        .send()
        .await
        .expect("POST");
    assert_eq!(res.status(), 400);

    let body: Value = res.json().await.expect("body");
    assert_eq!(body["error"]["code"], "VALIDATION_ERROR");

    // Aucun user créé.
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .expect("count");
    assert_eq!(count, 0);

    // Story 25-1b (AC 6) — ⚠️ ce silence a une AUTRE cause que celui du 410 :
    // le 400 survient AVANT l'ouverture de la transaction, donc le code
    // n'atteint jamais l'audit. Attribuer ce silence au rollback serait
    // s'appuyer sur un mécanisme qui n'opère pas ici.
    // ⚠️ Ici l'absolu NON FILTRÉ est exact, et c'est la forme la PLUS FORTE
    // disponible : ce test commence par `truncate_all` et n'exerce aucune route
    // tracée. Un filtre par action laisserait passer un refactor qui tracerait
    // le refus sous un autre libellé.
    //
    // *Un patch dit « de propagation » l'avait affaibli en filtrant par action,
    // sur un motif — « mesurer un écart » — qui ne s'appliquait pas à ce test.
    // Rétabli en passe 2 : propager un remède hors de son domaine est une
    // régression.*
    let traces: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM audit_log")
        .fetch_one(&pool)
        .await
        .expect("comptage");
    assert_eq!(
        traces, 0,
        "refus en amont du `begin` : l'audit n'est jamais atteint, sous AUCUN libellé"
    );
}

/// T-A5 (Story 17-4a) — Validation email : email invalide → 400.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn setup_admin_with_invalid_email_returns_400(pool: MySqlPool) {
    truncate_all(&pool).await.expect("truncate");
    seed_stub_company_only(&pool).await.expect("seed stub");

    let app = spawn_app(pool.clone(), false).await;

    let res = app
        .client
        .post(app.url("/api/v1/setup/admin"))
        .json(&json!({
            "username": "first-admin",
            "password": "first-admin-password-secure-12",
            "email": "bad",
        }))
        .send()
        .await
        .expect("POST");
    assert_eq!(res.status(), 400);

    // Aucun user créé.
    let count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .expect("count");
    assert_eq!(count, 0);
}

/// T-A5 (Story 17-4a) — Validation email : email valide → succès + email persisté.
/// La réponse `/setup/admin` (`LoginResponse`) n'expose pas l'email, donc on
/// l'assert directement en base.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn setup_admin_with_valid_email_succeeds(pool: MySqlPool) {
    truncate_all(&pool).await.expect("truncate");
    seed_stub_company_only(&pool).await.expect("seed stub");

    let app = spawn_app(pool.clone(), false).await;

    let res = app
        .client
        .post(app.url("/api/v1/setup/admin"))
        .json(&json!({
            "username": "first-admin",
            "password": "first-admin-password-secure-12",
            "email": "admin@example.com",
        }))
        .send()
        .await
        .expect("POST");
    assert_eq!(res.status(), 200);

    let email: Option<String> =
        sqlx::query_scalar("SELECT email FROM users WHERE username = 'first-admin'")
            .fetch_one(&pool)
            .await
            .expect("fetch email");
    assert_eq!(email.as_deref(), Some("admin@example.com"));
}

/// AC #9 — Validation : username vide → 400 VALIDATION_ERROR.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn setup_admin_returns_400_on_empty_username(pool: MySqlPool) {
    truncate_all(&pool).await.expect("truncate");
    seed_stub_company_only(&pool).await.expect("seed stub");

    let app = spawn_app(pool, false).await;

    let res = app
        .client
        .post(app.url("/api/v1/setup/admin"))
        .json(&json!({
            "username": "   ",
            "password": "valid-password-with-enough-chars",
        }))
        .send()
        .await
        .expect("POST");
    assert_eq!(res.status(), 400);
}

/// AC #14 — Routes publiques exemptes du gate 423.
/// `/health` doit retourner 200 même si `users_exist=false`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn health_endpoint_bypasses_setup_gate(pool: MySqlPool) {
    let app = spawn_app(pool, false).await;

    let res = app
        .client
        .get(app.url("/health"))
        .send()
        .await
        .expect("GET /health");
    // /health peut retourner 200 ou 503 selon DB ; l'important est que ce ne soit PAS 423.
    assert_ne!(res.status(), 423, "/health must not be gated by setup");
}

/// AC #22 (CR Pass 1 AUD1-1) — Rate-limit déclenche 429 après N tentatives invalides.
/// Utilise `max_attempts=2` pour atteindre le bloc en 3 POSTs.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn setup_admin_rate_limit_returns_429(pool: MySqlPool) {
    truncate_all(&pool).await.expect("truncate");
    seed_stub_company_only(&pool).await.expect("seed stub");

    // Rate-limit serré pour ce test : 2 tentatives autorisées, la 3e bloque.
    let app = spawn_app_with_config(pool, false, test_config_with_max_attempts(2)).await;

    // 2 tentatives invalides (password trop court → 400 + record_failed_attempt).
    for i in 0..2 {
        let res = app
            .client
            .post(app.url("/api/v1/setup/admin"))
            .json(&json!({ "username": "admin", "password": "short" }))
            .send()
            .await
            .expect("POST");
        assert_eq!(res.status(), 400, "tentative {}: validation error", i + 1);
    }

    // 3e tentative → 429 (bloquée par rate-limit même avant validation).
    let res = app
        .client
        .post(app.url("/api/v1/setup/admin"))
        .json(&json!({
            "username": "admin",
            "password": "valid-password-12-chars",
        }))
        .send()
        .await
        .expect("POST blocked");
    assert_eq!(res.status(), 429, "rate-limit should block");

    // L'header Retry-After doit être présent (cohérent /auth/login).
    let retry_after = res.headers().get("retry-after");
    assert!(retry_after.is_some(), "Retry-After header expected on 429");
}

/// #173 — derrière un proxy déclaré (127.0.0.1), le premier compte compte le client,
/// une IPv6 par réseau `/64` ; la trace et l'audit portent l'adresse entière.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_premier_compte_compte_et_note_le_client(pool: MySqlPool) {
    truncate_all(&pool).await.expect("truncate");
    seed_stub_company_only(&pool).await.expect("seed stub");
    let mut config = test_config_with_max_attempts(2);
    config.trusted_proxies = vec!["127.0.0.1/32".parse().unwrap()];
    let app = spawn_app_with_config(pool.clone(), false, config).await;
    let capture = common::capture_trace::CaptureTrace::installer();

    const JUSTE: &str = "valid-password-12-chars";
    for (transmise, mot_de_passe, attendu) in [
        ("2001:db8:1:2::1", "short", 400),
        ("2001:db8:1:2::2", "short", 400),
        ("2001:db8:1:2::3", JUSTE, 429),
        ("2001:db8:1:3:a:b:c:d", JUSTE, 200),
    ] {
        let res = app
            .client
            .post(app.url("/api/v1/setup/admin"))
            .header("x-forwarded-for", transmise)
            .json(&json!({ "username": "admin", "password": mot_de_passe }))
            .send()
            .await
            .expect("POST");
        assert_eq!(res.status(), attendu, "{transmise}");
    }
    capture.exiger_ensemble(&["setup: rate limit triggered", "ip=2001:db8:1:2::3"]);
    let ip: String = sqlx::query_scalar(
        "SELECT CAST(JSON_VALUE(details_json, '$.ip') AS CHAR) FROM audit_log \
         WHERE action = 'user.created'",
    )
    .fetch_one(&pool)
    .await
    .expect("trace d'audit");
    assert_eq!(ip, "2001:db8:1:3:a:b:c:d");
}

/// AC #6 / AC1 — Race TOCTOU 2 usernames distincts : **garantie stricte** que le
/// verrou sentinelle (`SELECT _kesh_version id=1 FOR UPDATE`, Story 17-1) crée
/// au plus 1 admin (fermeture issue #133, ex-limitation L1 Story v011-5).
///
/// Deux requêtes concurrentes avec des usernames DIFFÉRENTS (`alice`/`bob`) — donc
/// non bloquées entre elles par la contrainte `UNIQUE username` — se sérialisent
/// sur le verrou sentinelle. Résultat **déterministe** :
/// - exactement **1** utilisateur en base après les deux requêtes ;
/// - l'ensemble des deux status HTTP == `{200, 410}` (un succès, un auto-disable),
///   dans un ordre quelconque (l'ordre alice/bob gagnant reste non déterministe).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn toctou_race_two_distinct_usernames_creates_exactly_one_admin(pool: MySqlPool) {
    truncate_all(&pool).await.expect("truncate");
    seed_stub_company_only(&pool).await.expect("seed stub");
    // La row sentinelle `_kesh_version (id=1)` est posée par la migration
    // 20260522000001 (`INSERT ... VALUES (1, '0.1.0', '0.1.0')`) appliquée par
    // `kesh_db::MIGRATOR` — indispensable pour que le `FOR UPDATE` verrouille.

    let app = spawn_app(pool.clone(), false).await;
    let base_url = app.base_url.clone();

    // Les deux requêtes partagent le même process backend (même AppState/pool)
    // → la contention DB se produit réellement sur le verrou sentinelle.
    let client_a = app.client.clone();
    let client_b = app.client.clone();
    let url_a = format!("{}/api/v1/setup/admin", base_url);
    let url_b = format!("{}/api/v1/setup/admin", base_url);

    let fut_a = tokio::spawn(async move {
        client_a
            .post(&url_a)
            .json(&json!({
                "username": "alice",
                "password": "alice-pw-12-chars-long",
            }))
            .send()
            .await
    });
    let fut_b = tokio::spawn(async move {
        client_b
            .post(&url_b)
            .json(&json!({
                "username": "bob",
                "password": "bob-pw-12-chars-long",
            }))
            .send()
            .await
    });

    let res_a = fut_a.await.expect("join A").expect("send A");
    let res_b = fut_b.await.expect("join B").expect("send B");

    // Exactement 1 admin : le verrou sentinelle garantit la sérialisation.
    let final_count: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM users")
        .fetch_one(&pool)
        .await
        .expect("count");
    assert_eq!(
        final_count,
        1,
        "le verrou sentinelle garantit exactement 1 admin (status A={}, B={})",
        res_a.status(),
        res_b.status()
    );

    // Le set des deux status == {200, 410}, ordre indifférent.
    let mut statuses = [res_a.status().as_u16(), res_b.status().as_u16()];
    statuses.sort_unstable();
    assert_eq!(
        statuses,
        [200, 410],
        "un succès (200) et un auto-disable (410), ordre indifférent"
    );

    // Story 25-1b (AC 6, 9) — ⛔ **EXACTEMENT UNE trace, comme il n'y a
    // exactement qu'un admin.** C'est la propriété la plus délicate de la
    // story : deux requêtes concourantes, un seul gagnant, et la trace doit
    // suivre le gagnant — ni zéro, ni deux.
    assert_eq!(
        user_created_traces(&pool).await,
        1,
        "une seule création, une seule trace — le perdant de la race a été \
         rollbacké, audit compris"
    );

    // ⛔ Et la trace suit LE GAGNANT. Sans ce lien, « exactement une » resterait
    // vrai même si la trace nommait le perdant.
    let audite: i64 =
        sqlx::query_scalar("SELECT entity_id FROM audit_log WHERE action = 'user.created' LIMIT 1")
            .fetch_one(&pool)
            .await
            .expect("entity_id de la trace");
    let survivant: i64 = sqlx::query_scalar("SELECT id FROM users LIMIT 1")
        .fetch_one(&pool)
        .await
        .expect("id du survivant");
    assert_eq!(
        audite, survivant,
        "la trace désigne l'utilisateur qui a réellement survécu à la race"
    );
}

/// Story v0174-session-1 (#890, AC-2) — l'assistant ne stocke que l'empreinte
/// du cookie de renouvellement qu'il pose (recalculée par
/// `common::independent_refresh_digest`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn setup_admin_stores_only_the_token_digest(pool: MySqlPool) {
    truncate_all(&pool).await.expect("truncate");
    seed_stub_company_only(&pool).await.expect("seed stub");
    let app = spawn_app(pool.clone(), false).await;

    let res = app
        .client
        .post(app.url("/api/v1/setup/admin"))
        .json(&json!({
            "username": "digest-admin",
            "password": "digest-admin-password-12",
        }))
        .send()
        .await
        .expect("setup POST");
    assert_eq!(res.status(), 200);
    let c = common::refresh_cookie(&res);

    let clear_rows: i64 = sqlx::query_scalar("SELECT COUNT(*) FROM refresh_tokens WHERE token = ?")
        .bind(&c)
        .fetch_one(&pool)
        .await
        .unwrap();
    assert_eq!(clear_rows, 0, "aucune ligne ne porte le jeton clair");
    let stored: Vec<String> = sqlx::query_scalar("SELECT token FROM refresh_tokens")
        .fetch_all(&pool)
        .await
        .unwrap();
    assert_eq!(
        stored,
        vec![common::independent_refresh_digest(&c)],
        "une ligne, qui porte l'empreinte du cookie"
    );
}
