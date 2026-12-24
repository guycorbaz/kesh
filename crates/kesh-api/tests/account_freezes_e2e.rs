//! Story 88-1a (AC-7, AC-8) — les routes du gel de compte :
//! `POST /api/v1/accounts/{id}/freeze` (Administrateur, Comptable, clé
//! `read-write`) et `POST /api/v1/accounts/{id}/freeze/release`
//! (Administrateur seul, fermée aux clés).
//!
//! Couvre : les rôles, les clés (et l'audit à leur nom), le `null` refusé à la
//! pose, le motif absent rendu comme le motif blanc, l'année hors plage, chaque
//! code de refus traversant la frontière HTTP avec son statut, la réponse qui
//! porte les bornes (et ne les porte pas pour un compte non gelé), l'isolation
//! entre sociétés, et le jour de Zurich (test de nuit).
//!
//! Pré-requis : MariaDB démarré. Fixtures synthétiques.

mod common;

use std::net::SocketAddr;
use std::sync::Arc;

use chrono::{DateTime, Duration, NaiveDate, TimeDelta, Utc};
use common::audit_traces::create_key_via_http;
use common::jour::aujourd_hui_test;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::{NewUser, Role};
use kesh_db::test_fixtures::{SeededCompany, mark_onboarding_complete, seed_accounting_company};
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
/// Le mot de passe de l'administrateur de `seed_accounting_company`.
const ADMIN_PASSWORD: &str = "admin123";

struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

impl TestApp {
    async fn post(&self, jeton: &str, chemin: &str, corps: Value) -> (u16, Value) {
        let resp = self
            .client
            .post(format!("{}{chemin}", self.base_url))
            .bearer_auth(jeton)
            .json(&corps)
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }

    async fn get(&self, jeton: &str, chemin: &str) -> (u16, Value) {
        let resp = self
            .client
            .get(format!("{}{chemin}", self.base_url))
            .bearer_auth(jeton)
            .send()
            .await
            .unwrap();
        let status = resp.status().as_u16();
        (status, resp.json().await.unwrap_or(Value::Null))
    }

    async fn login(&self, user: &str, password: &str) -> String {
        let resp = self
            .client
            .post(format!("{}/api/v1/auth/login", self.base_url))
            .json(&json!({ "username": user, "password": password }))
            .send()
            .await
            .unwrap();
        let body: Value = resp.json().await.unwrap();
        body["accessToken"].as_str().unwrap().to_string()
    }
}

async fn spawn_app(pool: &MySqlPool, horloge: Option<DateTime<Utc>>) -> TestApp {
    let config = Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        ADMIN_PASSWORD.to_string(),
        String::from_utf8(TEST_JWT_SECRET.to_vec()).unwrap(),
        TimeDelta::minutes(15),
        TimeDelta::days(30),
        TimeDelta::minutes(15),
        100,
        TimeDelta::minutes(30),
        12,
    );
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
    let mut state =
        AppState::new_for_tests(pool.clone(), Arc::new(config), Arc::new(rate_limiter), i18n);
    if let Some(instant) = horloge {
        state = common::horloge::avec_horloge(state, instant);
    }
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

struct Ctx {
    app: TestApp,
    s: SeededCompany,
    admin: String,
}

async fn monter(pool: &MySqlPool, horloge: Option<DateTime<Utc>>) -> Ctx {
    let s = seed_accounting_company(pool).await.expect("seed");
    mark_onboarding_complete(pool).await.expect("onboarding");
    let app = spawn_app(pool, horloge).await;
    let admin = app.login("admin", ADMIN_PASSWORD).await;
    Ctx { app, s, admin }
}

/// Crée un utilisateur du rôle donné dans la société et rend son jeton.
async fn jeton_de(ctx: &Ctx, pool: &MySqlPool, nom: &str, role: Role) -> String {
    let password = "utilisateur-test-pw-12345";
    let hash = kesh_api::auth::password::hash_password(password).expect("hash");
    kesh_db::repositories::users::create(
        pool,
        NewUser {
            username: nom.into(),
            password_hash: hash,
            role,
            active: true,
            company_id: ctx.s.company_id,
            email: None,
        },
    )
    .await
    .expect("utilisateur");
    ctx.app.login(nom, password).await
}

fn caisse(ctx: &Ctx) -> i64 {
    ctx.s.accounts["1000"]
}

fn pose(id: i64) -> String {
    format!("/api/v1/accounts/{id}/freeze")
}

fn levee(id: i64) -> String {
    format!("/api/v1/accounts/{id}/freeze/release")
}

fn iso(d: NaiveDate) -> String {
    d.format("%Y-%m-%d").to_string()
}

/// Le compte `id` tel que le rend `GET /api/v1/accounts`.
async fn compte_liste(ctx: &Ctx, id: i64) -> Value {
    let (s, b) = ctx
        .app
        .get(&ctx.admin, "/api/v1/accounts?includeArchived=true")
        .await;
    assert_eq!(s, 200, "{b}");
    b.as_array()
        .unwrap()
        .iter()
        .find(|a| a["id"] == json!(id))
        .cloned()
        .expect("compte dans la liste")
}

fn assert_message(s: u16, b: &Value, statut: u16, code: &str, fragment: &str) {
    assert_eq!(s, statut, "{b}");
    assert_eq!(b["error"]["code"], json!(code), "{b}");
    assert!(
        b["error"]["message"]
            .as_str()
            .is_some_and(|m| m.contains(fragment)),
        "message contenant « {fragment} » attendu : {b}"
    );
}

async fn bornes_sql(pool: &MySqlPool, id: i64, full: Option<&str>, amounts: Option<&str>) {
    sqlx::query(
        "UPDATE accounts SET frozen_full_through = ?, frozen_amounts_through = ? WHERE id = ?",
    )
    .bind(full)
    .bind(amounts)
    .bind(id)
    .execute(pool)
    .await
    .unwrap();
}

// ---------------------------------------------------------------------------
// Parcours nominal et réponse
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn poser_puis_lever_par_l_administrateur(pool: MySqlPool) {
    let ctx = monter(&pool, None).await;
    let id = caisse(&ctx);
    let hier = aujourd_hui_test() - Duration::days(1);
    let avant_hier = aujourd_hui_test() - Duration::days(2);

    // Un compte non gelé ne porte pas les champs.
    let non_gele = compte_liste(&ctx, id).await;
    assert!(non_gele.get("frozenFullThrough").is_none(), "{non_gele}");
    assert!(non_gele.get("frozenAmountsThrough").is_none(), "{non_gele}");
    let version = non_gele["version"].as_i64().unwrap();

    let (s, b) = ctx
        .app
        .post(
            &ctx.admin,
            &pose(id),
            json!({ "fullThrough": iso(avant_hier), "amountsThrough": iso(hier) }),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["frozenFullThrough"], json!(iso(avant_hier)));
    assert_eq!(b["frozenAmountsThrough"], json!(iso(hier)));
    assert_eq!(b["version"], json!(version + 1));

    let liste = compte_liste(&ctx, id).await;
    assert_eq!(liste["frozenFullThrough"], json!(iso(avant_hier)));
    assert_eq!(liste["frozenAmountsThrough"], json!(iso(hier)));

    // Levée : `null` retire, champ absent garde.
    let (s, b) = ctx
        .app
        .post(
            &ctx.admin,
            &levee(id),
            json!({ "fullThrough": null, "motif": "Erreur de pose" }),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    assert!(b.get("frozenFullThrough").is_none(), "{b}");
    assert_eq!(b["frozenAmountsThrough"], json!(iso(hier)));
    assert_eq!(b["version"], json!(version + 2));

    // Recul de la borne des montants.
    let (s, b) = ctx
        .app
        .post(
            &ctx.admin,
            &levee(id),
            json!({ "amountsThrough": iso(avant_hier), "motif": "Relevé corrigé" }),
        )
        .await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["frozenAmountsThrough"], json!(iso(avant_hier)));

    let actions = common::audit_actions(&pool, "account", id).await;
    assert_eq!(
        actions
            .iter()
            .filter(|a| a.as_str() == "account.frozen")
            .count(),
        1,
        "{actions:?}"
    );
    assert_eq!(
        actions
            .iter()
            .filter(|a| a.as_str() == "account.unfrozen")
            .count(),
        2,
        "{actions:?}"
    );
}

// ---------------------------------------------------------------------------
// Rôles et clés
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_comptable_pose_et_ne_leve_pas_la_consultation_ne_pose_pas(pool: MySqlPool) {
    let ctx = monter(&pool, None).await;
    let id = caisse(&ctx);
    let hier = iso(aujourd_hui_test() - Duration::days(1));
    let comptable = jeton_de(&ctx, &pool, "comptable", Role::Comptable).await;
    let consultation = jeton_de(&ctx, &pool, "consultation", Role::Consultation).await;

    let (s, b) = ctx
        .app
        .post(&consultation, &pose(id), json!({ "fullThrough": hier }))
        .await;
    assert_eq!(s, 403, "Consultation ne pose pas : {b}");

    let (s, b) = ctx
        .app
        .post(&comptable, &pose(id), json!({ "fullThrough": hier }))
        .await;
    assert_eq!(s, 200, "le Comptable pose : {b}");

    let (s, b) = ctx
        .app
        .post(
            &comptable,
            &levee(id),
            json!({ "fullThrough": null, "motif": "essai" }),
        )
        .await;
    assert_eq!(s, 403, "le Comptable ne lève pas : {b}");
    assert_eq!(
        compte_liste(&ctx, id).await["frozenFullThrough"],
        json!(hier),
        "un refus ne lève rien"
    );
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_cles_d_api(pool: MySqlPool) {
    let ctx = monter(&pool, None).await;
    let id = caisse(&ctx);
    let hier = iso(aujourd_hui_test() - Duration::days(1));
    let (_, lecture) = create_key_via_http(
        &ctx.app.client,
        &ctx.app.base_url,
        &ctx.admin,
        "lecture",
        "read",
    )
    .await;
    let (cle_id, ecriture) = create_key_via_http(
        &ctx.app.client,
        &ctx.app.base_url,
        &ctx.admin,
        "ecriture",
        "read-write",
    )
    .await;

    let (s, b) = ctx
        .app
        .post(&lecture, &pose(id), json!({ "fullThrough": hier }))
        .await;
    assert_eq!(s, 403, "{b}");
    assert_eq!(b["error"]["code"], json!("API_KEY_READ_ONLY"), "{b}");

    let (s, b) = ctx
        .app
        .post(&ecriture, &pose(id), json!({ "fullThrough": hier }))
        .await;
    assert_eq!(s, 200, "une clé read-write pose : {b}");
    let (actor_type, cle_lue, _user): (String, Option<i64>, i64) = sqlx::query_as(
        "SELECT actor_type, actor_api_key_id, user_id FROM audit_log \
         WHERE entity_type = 'account' AND entity_id = ? AND action = 'account.frozen' \
         ORDER BY id DESC LIMIT 1",
    )
    .bind(id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(actor_type, "api_key");
    assert_eq!(cle_lue, Some(cle_id));

    let (s, b) = ctx
        .app
        .post(
            &ecriture,
            &levee(id),
            json!({ "fullThrough": null, "motif": "essai" }),
        )
        .await;
    assert_eq!(s, 403, "{b}");
    assert_eq!(b["error"]["code"], json!("API_KEY_ADMIN_FORBIDDEN"), "{b}");
}

// ---------------------------------------------------------------------------
// Corps reçus et codes de refus
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_pose_refuse_null_et_l_annee_hors_plage(pool: MySqlPool) {
    let ctx = monter(&pool, None).await;
    let id = caisse(&ctx);
    for corps in [
        json!({ "fullThrough": null }),
        json!({ "amountsThrough": null }),
        json!({ "fullThrough": "0999-12-31" }),
        json!({ "amountsThrough": "0999-12-31" }),
    ] {
        let (s, b) = ctx.app.post(&ctx.admin, &pose(id), corps.clone()).await;
        assert_eq!(s, 400, "{corps} : {b}");
        assert_eq!(
            b["error"]["code"],
            json!("VALIDATION_ERROR"),
            "{corps} : {b}"
        );
    }
    let a = compte_liste(&ctx, id).await;
    assert!(a.get("frozenFullThrough").is_none(), "{a}");
    assert!(a.get("frozenAmountsThrough").is_none(), "{a}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn chaque_code_de_refus_traverse_la_frontiere(pool: MySqlPool) {
    let ctx = monter(&pool, None).await;
    let id = caisse(&ctx);
    let aujourd_hui = iso(aujourd_hui_test());
    let hier = iso(aujourd_hui_test() - Duration::days(1));
    let il_y_a_un_mois = iso(aujourd_hui_test() - Duration::days(30));

    // Pose : rien à faire, borne non passée.
    let (s, b) = ctx.app.post(&ctx.admin, &pose(id), json!({})).await;
    assert_message(s, &b, 400, "INVALID_INPUT", "au moins une date");
    let (s, b) = ctx
        .app
        .post(&ctx.admin, &pose(id), json!({ "fullThrough": aujourd_hui }))
        .await;
    assert_message(s, &b, 400, "INVALID_INPUT", "antérieure à aujourd'hui");

    // Levée : motif absent ou blanc, rien à lever, borne absente.
    let (s, b) = ctx
        .app
        .post(&ctx.admin, &levee(id), json!({ "fullThrough": null }))
        .await;
    assert_message(s, &b, 400, "INVALID_INPUT", "motif");
    let (s, b) = ctx
        .app
        .post(
            &ctx.admin,
            &levee(id),
            json!({ "fullThrough": null, "motif": "  " }),
        )
        .await;
    assert_message(s, &b, 400, "INVALID_INPUT", "motif");
    let (s, b) = ctx
        .app
        .post(&ctx.admin, &levee(id), json!({ "motif": "essai" }))
        .await;
    assert_message(s, &b, 400, "INVALID_INPUT", "au moins une date");
    let (s, b) = ctx
        .app
        .post(
            &ctx.admin,
            &levee(id),
            json!({ "fullThrough": null, "motif": "essai" }),
        )
        .await;
    assert_eq!(s, 409, "rien à lever : {b}");
    assert_eq!(b["error"]["code"], json!("ILLEGAL_STATE_TRANSITION"), "{b}");

    // Pose qui recule : 409.
    let (s, b) = ctx
        .app
        .post(&ctx.admin, &pose(id), json!({ "fullThrough": hier }))
        .await;
    assert_eq!(s, 200, "{b}");
    let (s, b) = ctx
        .app
        .post(
            &ctx.admin,
            &pose(id),
            json!({ "fullThrough": il_y_a_un_mois }),
        )
        .await;
    assert_eq!(s, 409, "{b}");
    assert_eq!(b["error"]["code"], json!("ILLEGAL_STATE_TRANSITION"), "{b}");

    // Recul au jour même : 400.
    let (s, b) = ctx
        .app
        .post(
            &ctx.admin,
            &levee(id),
            json!({ "fullThrough": aujourd_hui, "motif": "essai" }),
        )
        .await;
    assert_message(s, &b, 400, "INVALID_INPUT", "antérieure à aujourd'hui");

    // Compte introuvable : 404.
    let (s, b) = ctx
        .app
        .post(&ctx.admin, &pose(i64::MAX), json!({ "fullThrough": hier }))
        .await;
    assert_eq!(s, 404, "{b}");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_compte_d_une_autre_societe_rend_404(pool: MySqlPool) {
    let ctx = monter(&pool, None).await;
    let hier = iso(aujourd_hui_test() - Duration::days(1));
    let autre: i64 = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre société', 'Rue 1\n1000 Lausanne', 'Independant', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let compte: i64 = sqlx::query(
        "INSERT INTO accounts (company_id, number, name, account_type, postable) \
         VALUES (?, '1000', 'Caisse', 'Asset', TRUE)",
    )
    .bind(autre)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    bornes_sql(&pool, compte, Some("2020-12-31"), None).await;

    let (s, b) = ctx
        .app
        .post(&ctx.admin, &pose(compte), json!({ "amountsThrough": hier }))
        .await;
    assert_eq!(s, 404, "{b}");
    let (s, b) = ctx
        .app
        .post(
            &ctx.admin,
            &levee(compte),
            json!({ "fullThrough": null, "motif": "essai" }),
        )
        .await;
    assert_eq!(s, 404, "{b}");
    let (full, amounts): (Option<NaiveDate>, Option<NaiveDate>) = sqlx::query_as(
        "SELECT frozen_full_through, frozen_amounts_through FROM accounts WHERE id = ?",
    )
    .bind(compte)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(full, NaiveDate::from_ymd_opt(2020, 12, 31));
    assert_eq!(amounts, None);
}

// ---------------------------------------------------------------------------
// Le jour de Zurich (test de nuit)
// ---------------------------------------------------------------------------

/// À 00 h 30 le 1er janvier 2026 à Zurich (`2025-12-31T23:30:00Z`), une borne
/// au `2025-12-31` est acceptée, une borne au `2026-01-01` refusée — à la pose
/// comme au recul de la levée.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn aujourd_hui_est_le_jour_de_zurich_la_nuit(pool: MySqlPool) {
    let instant = DateTime::parse_from_rfc3339("2025-12-31T23:30:00Z")
        .unwrap()
        .with_timezone(&Utc);
    let ctx = monter(&pool, Some(instant)).await;
    let id = caisse(&ctx);

    let (s, b) = ctx
        .app
        .post(
            &ctx.admin,
            &pose(id),
            json!({ "fullThrough": "2026-01-01" }),
        )
        .await;
    assert_message(s, &b, 400, "INVALID_INPUT", "antérieure à aujourd'hui");
    let (s, b) = ctx
        .app
        .post(
            &ctx.admin,
            &pose(id),
            json!({ "fullThrough": "2025-12-31" }),
        )
        .await;
    assert_eq!(s, 200, "veille du jour suisse : {b}");

    bornes_sql(&pool, id, Some("2026-06-30"), None).await;
    let (s, b) = ctx
        .app
        .post(
            &ctx.admin,
            &levee(id),
            json!({ "fullThrough": "2026-01-01", "motif": "essai" }),
        )
        .await;
    assert_message(s, &b, 400, "INVALID_INPUT", "antérieure à aujourd'hui");
    let (s, b) = ctx
        .app
        .post(
            &ctx.admin,
            &levee(id),
            json!({ "fullThrough": "2025-12-31", "motif": "essai" }),
        )
        .await;
    assert_eq!(s, 200, "recul à la veille du jour suisse : {b}");
}
