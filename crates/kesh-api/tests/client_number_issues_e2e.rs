//! Story 106-1 (#2049, #2133) — numéros de client fautifs : le démarrage ne
//! refuse plus (`demarrage::remplir_numeros_client`), la route
//! `GET /api/v1/admin/client-number-issues` les signale à l'Administrateur, et
//! la modification d'une fiche fautive garde ses deux refus.
//!
//! Les collisions se posent par SQL (`UPDATE contacts SET client_number = …,
//! client_number_canonical = NULL`) : la contrainte d'unicité interdit de les
//! forger par l'API. Le refus à une clé d'API est tenu par
//! `admin_pat_denied_e2e.rs` (couple de la route dans `ADMIN_COUPLES`).
//! Données synthétiques seulement.

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::TimeDelta;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::demarrage::{ErreurDemarrage, remplir_numeros_client};
use kesh_api::{AppState, build_router};
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::users;
use serde_json::{Value, json};
use sqlx::MySqlPool;

mod common;

const PASSWORD: &str = "client-number-issues-pass-12";
const PATH: &str = "/api/v1/admin/client-number-issues";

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
        "client-number-issues-admin-password".to_string(),
        "test-secret-32-bytes-minimum-test-secret-padding".to_string(),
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

async fn seed_company(pool: &MySqlPool, id: i64) {
    sqlx::query(
        "INSERT INTO companies (id, name, address, org_type, accounting_language, instance_language) \
         VALUES (?, 'Test Company', 'Test Address', 'Independant', 'FR', 'FR')",
    )
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
}

async fn create_user(pool: &MySqlPool, username: &str, role: Role) {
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
    .unwrap();
}

async fn login(app: &TestApp, username: &str) -> String {
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({ "username": username, "password": PASSWORD }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    body["accessToken"].as_str().unwrap().to_string()
}

/// Insère un contact client et rend son id ; la canonique reste `NULL`.
async fn contact(pool: &MySqlPool, company: i64, name: &str, number: &str, active: bool) -> i64 {
    sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, active, client_number) \
         VALUES (?, 'Personne', ?, TRUE, ?, ?) RETURNING id",
    )
    .bind(company)
    .bind(name)
    .bind(active)
    .bind(number)
    .fetch_one(pool)
    .await
    .unwrap()
}

async fn issues(app: &TestApp, jwt: &str) -> reqwest::Response {
    app.client
        .get(app.url(PATH))
        .header("Authorization", format!("Bearer {jwt}"))
        .send()
        .await
        .unwrap()
}

/// Deux actifs en collision, un actif trop long, un archivé trop long, un sain,
/// et une collision dans une AUTRE société.
async fn poser_jeu(pool: &MySqlPool) -> (i64, i64, i64, i64) {
    seed_company(pool, 1).await;
    seed_company(pool, 2).await;
    let a = contact(pool, 1, "A", "CLI-1", true).await;
    let b = contact(pool, 1, "B", "CLI\u{200B}-1", true).await;
    let ligatures = "\u{FB01}".repeat(50);
    let long = contact(pool, 1, "Long", &ligatures, true).await;
    let _arch = contact(pool, 1, "Arch", &ligatures, false).await;
    contact(pool, 1, "Sain", "CLI-OK", true).await;
    contact(pool, 2, "X", "AUT-1", true).await;
    contact(pool, 2, "Y", "AUT\u{200B}-1", true).await;
    (a, b, long, 0)
}

/// AC5 — contenu, `count` en fiches, archivé absent, autre société absente.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn route_lists_faulty_cards_of_the_callers_company(pool: MySqlPool) {
    let (a, b, long, _) = poser_jeu(&pool).await;
    create_user(&pool, "admin1", Role::Admin).await;
    let app = spawn_app(pool).await;
    let jwt = login(&app, "admin1").await;

    let resp = issues(&app, &jwt).await;
    assert_eq!(resp.status(), 200);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["count"], 3, "2 en collision + 1 trop long : {body}");
    let groupes = body["collisions"].as_array().unwrap();
    assert_eq!(
        groupes.len(),
        1,
        "un seul groupe (l'autre société est exclue)"
    );
    let ids: Vec<i64> = groupes[0]["contacts"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| c["id"].as_i64().unwrap())
        .collect();
    assert_eq!(ids, vec![a, b]);
    assert_eq!(groupes[0]["contacts"][0]["clientNumber"], "CLI-1");
    let longs = body["overlong"].as_array().unwrap();
    assert_eq!(
        longs.len(),
        1,
        "l'archivé trop long n'y figure pas : {body}"
    );
    assert_eq!(longs[0]["contactId"], long);
    assert_eq!(longs[0]["canonicalChars"], 100);
}

/// AC5 — base saine : `count` 0.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn route_is_empty_on_a_healthy_base(pool: MySqlPool) {
    seed_company(&pool, 1).await;
    contact(&pool, 1, "S", "CLI-1", true).await;
    create_user(&pool, "admin1", Role::Admin).await;
    let app = spawn_app(pool).await;
    let jwt = login(&app, "admin1").await;
    let body: Value = issues(&app, &jwt).await.json().await.unwrap();
    assert_eq!(body["count"], 0);
    assert!(body["collisions"].as_array().unwrap().is_empty());
    assert!(body["overlong"].as_array().unwrap().is_empty());
}

/// AC5 — Comptable et Consultation : 403.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn route_is_forbidden_below_admin(pool: MySqlPool) {
    seed_company(&pool, 1).await;
    create_user(&pool, "compta", Role::Comptable).await;
    create_user(&pool, "lecteur", Role::Consultation).await;
    let app = spawn_app(pool).await;
    for user in ["compta", "lecteur"] {
        let jwt = login(&app, user).await;
        assert_eq!(issues(&app, &jwt).await.status(), 403, "{user}");
    }
}

async fn version_of(pool: &MySqlPool, id: i64) -> i32 {
    sqlx::query_scalar("SELECT version FROM contacts WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

fn put_contact(number: &str, version: i32) -> Value {
    json!({
        "contactType": "Personne", "name": "B", "firstName": "B", "lastName": "B",
        "isClient": true, "clientNumber": number, "version": version
    })
}

/// AC6 — corriger le numéro d'une fiche, ou l'archiver, éteint le signal
/// (la lecture est vivante).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn correcting_or_archiving_a_card_clears_the_signal(pool: MySqlPool) {
    seed_company(&pool, 1).await;
    let _a = contact(&pool, 1, "A", "CLI-1", true).await;
    let b = contact(&pool, 1, "B", "CLI\u{200B}-1", true).await;
    let ligatures = "\u{FB01}".repeat(50);
    let long = contact(&pool, 1, "Long", &ligatures, true).await;
    create_user(&pool, "admin1", Role::Admin).await;
    let app = spawn_app(pool.clone()).await;
    let jwt = login(&app, "admin1").await;
    assert_eq!(
        issues(&app, &jwt).await.json::<Value>().await.unwrap()["count"],
        3
    );

    // Changer le numéro de B : la collision disparaît (reste l'actif trop long).
    let resp = app
        .client
        .put(app.url(&format!("/api/v1/contacts/{b}")))
        .header("Authorization", format!("Bearer {jwt}"))
        .json(&put_contact("CLI-2", version_of(&pool, b).await))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200, "{:?}", resp.text().await);
    assert_eq!(
        issues(&app, &jwt).await.json::<Value>().await.unwrap()["count"],
        1
    );

    // Archiver l'actif trop long éteint le dernier signal.
    let resp = app
        .client
        .put(app.url(&format!("/api/v1/contacts/{long}/archive")))
        .header("Authorization", format!("Bearer {jwt}"))
        .json(&json!({ "version": version_of(&pool, long).await }))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 200);
    assert_eq!(
        issues(&app, &jwt).await.json::<Value>().await.unwrap()["count"],
        0
    );
}

/// AC12 — modifier une fiche fautive sans changer son numéro : 409 quand
/// l'autre membre porte la canonique ; un actif à canonique trop longue est
/// refusé à toute modification. Garde deux refus existants (mutation M20).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn editing_a_faulty_card_keeps_its_two_refusals(pool: MySqlPool) {
    seed_company(&pool, 1).await;
    let a = contact(&pool, 1, "A", "CLI-1", true).await;
    let b = contact(&pool, 1, "B", "CLI\u{200B}-1", true).await;
    let ligatures = "\u{FB01}".repeat(50);
    let long = contact(&pool, 1, "Long", &ligatures, true).await;
    // A porte la canonique ; B est la fiche fautive qu'on modifie.
    sqlx::query("UPDATE contacts SET client_number_canonical = 'cli-1' WHERE id = ?")
        .bind(a)
        .execute(&pool)
        .await
        .unwrap();
    create_user(&pool, "compta", Role::Comptable).await;
    let app = spawn_app(pool.clone()).await;
    let jwt = login(&app, "compta").await;

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/contacts/{b}")))
        .header("Authorization", format!("Bearer {jwt}"))
        .json(&put_contact("CLI\u{200B}-1", version_of(&pool, b).await))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 409);
    let body: Value = resp.json().await.unwrap();
    assert_eq!(body["error"]["code"], "CLIENT_NUMBER_ALREADY_EXISTS");

    let resp = app
        .client
        .put(app.url(&format!("/api/v1/contacts/{long}")))
        .header("Authorization", format!("Bearer {jwt}"))
        .json(&put_contact(&ligatures, version_of(&pool, long).await))
        .send()
        .await
        .unwrap();
    assert_eq!(resp.status(), 400);
    let texte = resp.text().await.unwrap();
    assert!(texte.contains("dépasse 50 caractères"), "{texte}");
}

// ── `demarrage::remplir_numeros_client` ──────────────────────────────────

/// AC3 — des fiches fautives ne donnent pas `Err` : les saines sont remplies,
/// les fautives gardent leurs colonnes, l'archivé trop long n'est pas signalé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn startup_does_not_fail_on_faulty_cards(pool: MySqlPool) {
    let (a, b, long, _) = poser_jeu(&pool).await;
    let sain: i64 = sqlx::query_scalar("SELECT id FROM contacts WHERE name = 'Sain'")
        .fetch_one(&pool)
        .await
        .unwrap();
    let rapport = remplir_numeros_client(&pool)
        .await
        .expect("des fiches fautives ne font pas échouer le démarrage");
    assert!(!rapport.est_vide());
    let texte = rapport.rapport();
    assert!(
        texte.contains("CLI-1") && texte.contains(&format!("contact {long}")),
        "{texte}"
    );
    let canon: Vec<Option<String>> = sqlx::query_scalar(
        "SELECT CAST(client_number_canonical AS CHAR) FROM contacts \
         WHERE id IN (?, ?, ?) ORDER BY id",
    )
    .bind(a)
    .bind(b)
    .bind(long)
    .fetch_all(&pool)
    .await
    .unwrap();
    assert_eq!(canon, vec![None, None, None], "fautives inchangées");
    let c: Option<String> = sqlx::query_scalar(
        "SELECT CAST(client_number_canonical AS CHAR) FROM contacts WHERE id = ?",
    )
    .bind(sain)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(c.as_deref(), Some("cli-ok"));
}

/// AC7 — pool fermé : `Connexion`, message « connexion impossible ».
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn startup_reports_a_connection_failure(pool: MySqlPool) {
    pool.close().await;
    let err = remplir_numeros_client(&pool).await.expect_err("pool fermé");
    assert!(matches!(err, ErreurDemarrage::Connexion(_)), "{err:?}");
    assert!(err.to_string().contains("connexion impossible"), "{err}");
}

/// AC11 — une panne en cours de traitement : `Traitement`, message distinct.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn startup_reports_a_failure_during_processing(pool: MySqlPool) {
    seed_company(&pool, 1).await;
    contact(&pool, 1, "S", "CLI-1", true).await;
    sqlx::raw_sql(
        "CREATE TRIGGER boom BEFORE UPDATE ON contacts FOR EACH ROW \
         SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'panne simulée'",
    )
    .execute(&pool)
    .await
    .unwrap();
    let err = remplir_numeros_client(&pool)
        .await
        .expect_err("la panne remonte");
    assert!(matches!(err, ErreurDemarrage::Traitement(_)), "{err:?}");
    assert!(
        err.to_string()
            .contains("erreur de base de données pendant le traitement"),
        "{err}"
    );
}
