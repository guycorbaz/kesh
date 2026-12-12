//! End-to-end HTTP — #2074 : une recherche dont le terme contient « @ » ou
//! « % » rend 200, jamais 500 (`INTERNAL_ERROR`), sur toutes les routes qui
//! portent un paramètre `search`.
//!
//! Le **statut 200 est affirmé avant `.json()`** : le helper des autres
//! harnais décode sans le regarder, et un 500 y devient une erreur de
//! décodage, non un échec lisible.
//!
//! Harnais calqué sur `contact_client_number_e2e.rs`.

use std::net::SocketAddr;
use std::sync::Arc;
use std::time::Duration;

use chrono::TimeDelta;
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::users;
use serde_json::json;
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
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        "e2e-test-password".to_string(),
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
            std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    );
    let state = AppState::new_for_tests(pool, Arc::new(config), Arc::new(rate_limiter), i18n);

    let app = build_router(state.clone(), "nonexistent-static-dir".to_string());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind should succeed");
    let addr: SocketAddr = listener.local_addr().unwrap();

    tokio::spawn(async move {
        axum::serve(
            listener,
            app.into_make_service_with_connect_info::<SocketAddr>(),
        )
        .await
        .unwrap();
    });

    let deadline = Duration::from_secs(2);
    let start = std::time::Instant::now();
    loop {
        match tokio::net::TcpStream::connect(addr).await {
            Ok(_) => break,
            Err(_) if start.elapsed() < deadline => {
                tokio::time::sleep(Duration::from_millis(5)).await;
            }
            Err(e) => panic!("test server did not become ready: {e}"),
        }
    }

    TestApp {
        base_url: format!("http://{}", addr),
        client: reqwest::Client::new(),
    }
}

async fn login(app: &TestApp, username: &str, password: &str) -> String {
    let resp = app
        .client
        .post(app.url("/api/v1/auth/login"))
        .json(&json!({"username": username, "password": password}))
        .send()
        .await
        .expect("login should succeed");
    let body: serde_json::Value = resp.json().await.expect("json body");
    body["accessToken"]
        .as_str()
        .expect("accessToken present")
        .to_string()
}

async fn setup(pool: &MySqlPool) -> (TestApp, String) {
    let company_result = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Recherche Co', 'Test Address\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(pool)
    .await
    .expect("company insert");
    let company_id = company_result.last_insert_id() as i64;
    users::create(
        pool,
        NewUser {
            username: "rech_user".to_string(),
            password_hash: hash_password("password-12345").expect("hash"),
            role: Role::Comptable,
            active: true,
            company_id,
            email: None,
        },
    )
    .await
    .expect("user create");
    let app = spawn_app(pool.clone()).await;
    let token = login(&app, "rech_user", "password-12345").await;
    (app, token)
}

async fn post_contact(app: &TestApp, token: &str, name: &str, email: &str) {
    let resp = app
        .client
        .post(app.url("/api/v1/contacts"))
        .header("Authorization", format!("Bearer {token}"))
        .json(&json!({
            "contactType": "Entreprise",
            "name": name,
            "isClient": true,
            "isSupplier": false,
            "email": email,
        }))
        .send()
        .await
        .expect("post contact");
    assert_eq!(resp.status(), 201, "création du contact {name}");
}

/// GET avec `search` ; le statut est affirmé **avant** le décodage.
async fn get_200(app: &TestApp, token: &str, path: &str, term: &str) -> Option<serde_json::Value> {
    let resp = app
        .client
        .get(app.url(path))
        .query(&[("search", term)])
        .header("Authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("request");
    let status = resp.status();
    let is_json = resp
        .headers()
        .get("content-type")
        .and_then(|v| v.to_str().ok())
        .is_some_and(|v| v.contains("json"));
    let text = resp.text().await.expect("body");
    assert_eq!(status, 200, "GET {path}?search={term:?} : {text}");
    is_json.then(|| serde_json::from_str(&text).expect("json"))
}

const TERMES: [&str; 6] = ["test@exemple.ch", "a@b", "@", "test@", "%", "%%"];

/// AC-2 : l'adresse retrouve le contact cible, et pas le témoin ; « % » rend
/// 200 et une liste vide.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn contacts_adresse_retrouve_le_contact(pool: MySqlPool) {
    let (app, token) = setup(&pool).await;
    post_contact(&app, &token, "Dupont Marie", "test@exemple.ch").await;
    post_contact(&app, &token, "Témoin Zeta SA", "zeta@autre.ch").await;

    for terme in ["test@exemple.ch", "test@", "@exemple.ch"] {
        let body = get_200(&app, &token, "/api/v1/contacts", terme)
            .await
            .expect("json");
        let noms: Vec<&str> = body["items"]
            .as_array()
            .expect("items")
            .iter()
            .map(|c| c["name"].as_str().expect("name"))
            .collect();
        assert!(noms.contains(&"Dupont Marie"), "terme {terme:?} : {noms:?}");
        assert!(
            !noms.contains(&"Témoin Zeta SA"),
            "terme {terme:?} : le témoin ne doit pas ressortir ({noms:?})"
        );
    }
    for terme in ["%", "%%"] {
        let body = get_200(&app, &token, "/api/v1/contacts", terme)
            .await
            .expect("json");
        assert!(
            body["items"].as_array().expect("items").is_empty(),
            "terme {terme:?}"
        );
    }
    for terme in TERMES {
        get_200(&app, &token, "/api/v1/contacts", terme).await;
    }
}

/// AC-3, AC-5 : factures clients (liste, échéancier, export CSV), articles,
/// factures fournisseur (non-régression) rendent 200 pour tous les termes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn autres_routes_rendent_200(pool: MySqlPool) {
    let (app, token) = setup(&pool).await;
    post_contact(&app, &token, "Dupont Marie", "test@exemple.ch").await;
    for path in [
        "/api/v1/invoices",
        "/api/v1/invoices/due-dates",
        "/api/v1/invoices/due-dates/export.csv",
        "/api/v1/products",
        "/api/v1/supplier-invoices",
    ] {
        for terme in TERMES {
            get_200(&app, &token, path, terme).await;
        }
    }
}
