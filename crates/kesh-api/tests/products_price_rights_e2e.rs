//! End-to-end HTTP — Story 70-1c (#1832, DP18 à DP23) : les droits sur
//! l'historique des prix d'un article.
//!
//! *Un comptable allonge l'historique des prix, et n'en change que le prix daté
//! d'aujourd'hui, par sa propre route* (Story 70-1b-4, G1). Un test
//! par case de la matrice de l'AC-2 (rôle par rôle : Consultation, Comptable,
//! Admin connecté, clé d'un Comptable, clé d'un Admin), un par paire de
//! l'AC-4 (ordre des contrôles de F5), ceux de la frontière de Zurich (AC-3).
//!
//! Montage : l'horloge de l'état est **arrêtée** (2026-06-15 à midi par
//! défaut) ; `products.created_at` est posé par MariaDB à l'heure réelle, il
//! se pose donc **par SQL** quand un cas en dépend (AC-2, DP20).

mod common;

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{DateTime, TimeDelta, TimeZone, Utc};
use kesh_api::auth::password::hash_password;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::users;
use kesh_db::test_fixtures::seed_accounting_company;
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";
const ADMIN_PASSWORD: &str = "admin123";
const USER_PASSWORD: &str = "password123";

/// Les cinq acteurs de la matrice (AC-2), dans l'ordre de ses colonnes.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Who {
    Consultation,
    Comptable,
    Admin,
    CleComptable,
    CleAdmin,
}

const WHO: [Who; 5] = [
    Who::Consultation,
    Who::Comptable,
    Who::Admin,
    Who::CleComptable,
    Who::CleAdmin,
];

/// Réponse attendue : (statut, code d'erreur ; `""` = pas de code à contrôler).
type Expect = (u16, &'static str);

struct Ctx {
    base_url: String,
    client: reqwest::Client,
    pool: MySqlPool,
    /// Un jeton par acteur, dans l'ordre de [`WHO`] ; la clé `read` à part.
    tokens: [String; 5],
    key_read: String,
    company_id: i64,
}

impl Ctx {
    fn token(&self, who: Who) -> &str {
        &self.tokens[WHO.iter().position(|w| *w == who).unwrap()]
    }

    fn url(&self, path: &str) -> String {
        format!("{}{}", self.base_url, path)
    }

    async fn send(
        &self,
        method: reqwest::Method,
        token: &str,
        path: &str,
        body: Option<Value>,
    ) -> reqwest::Response {
        let mut rb = self
            .client
            .request(method, self.url(path))
            .bearer_auth(token);
        if let Some(b) = body {
            rb = rb.json(&b);
        }
        rb.send().await.unwrap()
    }

    async fn admin_json(&self, method: reqwest::Method, path: &str, body: Value) -> Value {
        let r = self
            .send(method, self.token(Who::Admin), path, Some(body))
            .await;
        let st = r.status();
        let v: Value = r.json().await.unwrap();
        assert!(st.is_success(), "montage admin {path} : {st} {v}");
        v
    }
}

fn instant_defaut() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 6, 15, 12, 0, 0).unwrap()
}

/// Serveur de test à l'horloge `instant`, société peuplée, cinq acteurs et une
/// clé `read`.
async fn spawn(pool: MySqlPool, instant: DateTime<Utc>) -> Ctx {
    let seeded = seed_accounting_company(&pool).await.unwrap();
    let company_id = seeded.company_id;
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
            Path::new(env!("CARGO_MANIFEST_DIR"))
                .parent()
                .unwrap()
                .join("kesh-i18n/locales")
                .as_path(),
        )
        .expect("load test i18n"),
    );
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
    let state =
        AppState::new_for_tests(pool.clone(), Arc::new(config), Arc::new(rate_limiter), i18n);
    let state = common::horloge::avec_horloge(state, instant);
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
    let client = reqwest::Client::new();
    let base_url = format!("http://{addr}");

    async fn login(client: &reqwest::Client, base: &str, user: &str, pw: &str) -> String {
        let resp = client
            .post(format!("{base}/api/v1/auth/login"))
            .json(&json!({ "username": user, "password": pw }))
            .send()
            .await
            .unwrap();
        assert_eq!(resp.status(), 200, "login {user}");
        let body: Value = resp.json().await.unwrap();
        body["accessToken"].as_str().unwrap().to_string()
    }
    for (name, role) in [
        ("comptable701", Role::Comptable),
        ("consultation701", Role::Consultation),
    ] {
        users::create(
            &pool,
            NewUser {
                username: name.into(),
                password_hash: hash_password(USER_PASSWORD).unwrap(),
                role,
                active: true,
                company_id,
                email: None,
            },
        )
        .await
        .unwrap();
    }
    let admin = login(&client, &base_url, "admin", ADMIN_PASSWORD).await;
    let comptable = login(&client, &base_url, "comptable701", USER_PASSWORD).await;
    let consultation = login(&client, &base_url, "consultation701", USER_PASSWORD).await;
    let (_, cle_comptable) =
        common::create_key_via_http(&client, &base_url, &comptable, "k-comptable", "read-write")
            .await;
    let (_, cle_admin) =
        common::create_key_via_http(&client, &base_url, &admin, "k-admin", "read-write").await;
    let (_, key_read) =
        common::create_key_via_http(&client, &base_url, &admin, "k-read", "read").await;
    Ctx {
        base_url,
        client,
        pool,
        tokens: [consultation, comptable, admin, cle_comptable, cle_admin],
        key_read,
        company_id,
    }
}

// ---------------------------------------------------------------------------
// Montage des articles et relevés d'état
// ---------------------------------------------------------------------------

/// L'état d'un article d'avant un geste : un refus doit le laisser identique
/// (DP22) — version, **nom et autres champs du corps du `PUT`**, historique,
/// `audit_log`.
#[derive(Debug, PartialEq)]
struct Snap {
    version: i32,
    name: String,
    description: Option<String>,
    vat_rate: String,
    product_type: String,
    revenue_account: Option<i64>,
    prices: Vec<(String, String)>,
    audit: i64,
}

async fn snap(pool: &MySqlPool, id: i64) -> Snap {
    let (version, name, description, vat, product_type, revenue_account): (
        i32,
        String,
        Option<String>,
        String,
        String,
        Option<i64>,
    ) = sqlx::query_as(
        "SELECT version, name, description, CAST(vat_rate AS CHAR), product_type, \
         default_revenue_account_id FROM products WHERE id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap();
    let prices: Vec<(String, String)> = sqlx::query_as(
        "SELECT CAST(valid_from AS CHAR), CAST(unit_price AS CHAR) FROM product_prices \
         WHERE product_id = ? ORDER BY valid_from",
    )
    .bind(id)
    .fetch_all(pool)
    .await
    .unwrap();
    let audit: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'product' AND entity_id = ?",
    )
    .bind(id)
    .fetch_one(pool)
    .await
    .unwrap();
    Snap {
        version,
        name,
        description,
        vat_rate: vat,
        product_type,
        revenue_account,
        prices,
        audit,
    }
}

/// L'état d'un article au moment du geste de la matrice.
#[derive(Clone, Copy, Debug)]
enum Fixture {
    /// Créé « aujourd'hui » (`created_at` posé à l'instant de l'horloge, DP20) :
    /// une entrée du jour, celle de la création.
    CreeAujourdhui,
    /// Créé la veille (`created_at` à une veille) : une entrée du jour existe,
    /// le verrou du jour mord.
    Ancien,
    /// Ancien, l'entrée de création déplacée à la veille : **aucune entrée du
    /// jour** ; la date du jour est libre.
    AncienSansEntreeDuJour,
    /// `AncienSansEntreeDuJour` + une entrée **future** (2026-09-01, 130.00) :
    /// « prix futur existant, aucune entrée du jour » (M13, fixture SQL).
    AncienPrixFuturSeul,
    /// `Ancien` + une entrée future (2026-09-01) : deux entrées, une retirable
    /// et la date future déjà portée.
    AncienAvecFutur,
}

const CREE_VEILLE: &str = "2026-06-14 12:00:00";
const CREE_AUJOURDHUI: &str = "2026-06-15 12:00:00";

/// Crée l'article `nom` (par l'admin, 100.00, au jour de l'horloge) puis monte
/// la fixture ; rend `(id, version)` relue de la base.
async fn article(ctx: &Ctx, nom: &str, fixture: Fixture) -> (i64, i32) {
    let p = ctx
        .admin_json(
            reqwest::Method::POST,
            "/api/v1/products",
            json!({ "name": nom, "unitPrice": "100.00", "vatRate": "8.10" }),
        )
        .await;
    let id = p["id"].as_i64().unwrap();
    let created_at = match fixture {
        Fixture::CreeAujourdhui => CREE_AUJOURDHUI,
        _ => CREE_VEILLE,
    };
    sqlx::query("UPDATE products SET created_at = ? WHERE id = ?")
        .bind(created_at)
        .bind(id)
        .execute(&ctx.pool)
        .await
        .unwrap();
    if matches!(
        fixture,
        Fixture::AncienSansEntreeDuJour | Fixture::AncienPrixFuturSeul
    ) {
        deplacer_entree_du_jour(ctx, id).await;
    }
    if matches!(
        fixture,
        Fixture::AncienPrixFuturSeul | Fixture::AncienAvecFutur
    ) {
        let v = version_de(&ctx.pool, id).await;
        ctx.admin_json(
            reqwest::Method::POST,
            &format!("/api/v1/products/{id}/prices"),
            json!({ "validFrom": "2026-09-01", "unitPrice": "130.00", "version": v }),
        )
        .await;
    }
    (id, version_de(&ctx.pool, id).await)
}

/// L'entrée de création (datée du jour de l'horloge) passe à la veille,
/// 2026-06-14 (hors horloge d'été ou d'hiver des cas de Zurich : voir
/// [`deplacer_entree_vers`]).
async fn deplacer_entree_du_jour(ctx: &Ctx, id: i64) {
    deplacer_entree_vers(ctx, id, "2026-06-14").await;
}

async fn deplacer_entree_vers(ctx: &Ctx, id: i64, jour: &str) {
    sqlx::query("UPDATE product_prices SET valid_from = ? WHERE product_id = ?")
        .bind(jour)
        .bind(id)
        .execute(&ctx.pool)
        .await
        .unwrap();
}

async fn version_de(pool: &MySqlPool, id: i64) -> i32 {
    sqlx::query_scalar("SELECT version FROM products WHERE id = ?")
        .bind(id)
        .fetch_one(pool)
        .await
        .unwrap()
}

async fn code_de(resp: reqwest::Response) -> (u16, String) {
    let st = resp.status().as_u16();
    let body: Value = resp.json().await.unwrap_or(Value::Null);
    (
        st,
        body["error"]["code"]
            .as_str()
            .unwrap_or_default()
            .to_string(),
    )
}

/// Le geste d'une case de la matrice.
#[derive(Clone)]
enum Gesture {
    Post {
        valid_from: String,
        price: String,
    },
    /// `name` vide : le nom de l'article de la ligne, suivi de « (modifié) » : le nom
    /// change, pour prouver qu'un refus ne l'enregistre pas (DP22).
    Put {
        name: String,
        price: String,
    },
    /// Retire l'entrée **future** (2026-09-01) : exige `AncienAvecFutur`.
    Delete,
    /// Remplace le montant de l'entrée datée `valid_from` (Story 70-1b-4).
    Replace {
        valid_from: String,
        price: String,
    },
}

fn replace(valid_from: &str, price: &str) -> Gesture {
    Gesture::Replace {
        valid_from: valid_from.into(),
        price: price.into(),
    }
}

fn post(valid_from: &str, price: &str) -> Gesture {
    Gesture::Post {
        valid_from: valid_from.into(),
        price: price.into(),
    }
}

fn put(name: &str, price: &str) -> Gesture {
    Gesture::Put {
        name: name.into(),
        price: price.into(),
    }
}

async fn jouer(ctx: &Ctx, token: &str, id: i64, version: i32, g: &Gesture) -> reqwest::Response {
    match g {
        Gesture::Post { valid_from, price } => {
            ctx.send(
                reqwest::Method::POST,
                token,
                &format!("/api/v1/products/{id}/prices"),
                Some(json!({ "validFrom": valid_from, "unitPrice": price, "version": version })),
            )
            .await
        }
        Gesture::Put { name, price } => {
            ctx.send(
                reqwest::Method::PUT,
                token,
                &format!("/api/v1/products/{id}"),
                Some(json!({
                    "name": name, "unitPrice": price, "vatRate": "8.10", "version": version
                })),
            )
            .await
        }
        Gesture::Delete => {
            let price_id = entree_du(&ctx.pool, id, "2026-09-01").await;
            ctx.send(
                reqwest::Method::DELETE,
                token,
                &format!("/api/v1/products/{id}/prices/{price_id}?version={version}"),
                None,
            )
            .await
        }
        Gesture::Replace { valid_from, price } => {
            let price_id = entree_du(&ctx.pool, id, valid_from).await;
            ctx.send(
                reqwest::Method::PUT,
                token,
                &format!("/api/v1/products/{id}/prices/{price_id}"),
                Some(json!({ "unitPrice": price, "version": version })),
            )
            .await
        }
    }
}

/// L'`id` de l'entrée de l'historique datée `jour`.
async fn entree_du(pool: &MySqlPool, id: i64, jour: &str) -> i64 {
    sqlx::query_scalar("SELECT id FROM product_prices WHERE product_id = ? AND valid_from = ?")
        .bind(id)
        .bind(jour)
        .fetch_one(pool)
        .await
        .unwrap()
}

/// Une ligne de la matrice : pour chaque acteur, un article **neuf** monté selon
/// `fixture`, le geste, puis le statut et le code attendus ; un refus n'écrit
/// rien (snapshot identique), un geste permis fait monter la `version`.
async fn ligne(ctx: &Ctx, etiquette: &str, fixture: Fixture, g: Gesture, attendus: [Expect; 5]) {
    let mut ecarts: Vec<String> = Vec::new();
    for (who, (statut, code)) in WHO.iter().zip(attendus) {
        let nom = format!("{etiquette} {who:?}");
        let (id, version) = article(ctx, &nom, fixture).await;
        let avant = snap(&ctx.pool, id).await;
        let g = match &g {
            Gesture::Put { name, price } if name.is_empty() => {
                put(&format!("{nom} (modifié)"), price)
            }
            autre => autre.clone(),
        };
        let resp = jouer(ctx, ctx.token(*who), id, version, &g).await;
        let (st, c) = code_de(resp).await;
        if (st, c.as_str()) != (statut, code) {
            ecarts.push(format!(
                "{etiquette} : {who:?} (attendu {statut} {code}, reçu {st} {c})"
            ));
        }
        let apres = snap(&ctx.pool, id).await;
        if statut >= 400 {
            if apres != avant {
                ecarts.push(format!("{etiquette} : {who:?} — un refus n'écrit rien"));
            }
        } else if apres.version != avant.version + 1 {
            ecarts.push(format!("{etiquette} : {who:?} — la version monte"));
        }
    }
    // Tous les écarts de la ligne sont rapportés d'un coup (un seul acteur en
    // échec ne masque pas les autres).
    assert!(
        ecarts.is_empty(),
        "écarts de la matrice :\n{}",
        ecarts.join("\n")
    );
}

const F: (u16, &str) = (403, "FORBIDDEN");
const PASSE: (u16, &str) = (403, "PRODUCT_PRICE_PAST_FORBIDDEN");
const VERROU: (u16, &str) = (403, "PRODUCT_PRICE_TODAY_LOCKED");
const PRIS: (u16, &str) = (409, "PRODUCT_PRICE_DATE_TAKEN");
const PAS_DU_JOUR: (u16, &str) = (409, "PRODUCT_PRICE_NOT_TODAY");
const CLE_ADMIN: (u16, &str) = (403, "API_KEY_ADMIN_FORBIDDEN");
const OK200: (u16, &str) = (200, "");
const OK201: (u16, &str) = (201, "");

// ---------------------------------------------------------------------------
// AC-2 — la matrice, rôle par rôle
// ---------------------------------------------------------------------------

/// `POST` à la date du jour, libre (mutation M2 : `<` devenu `<=`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn matrice_post_date_du_jour_libre(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    ligne(
        &ctx,
        "post-jour",
        Fixture::AncienSansEntreeDuJour,
        post("2026-06-15", "110.00"),
        [F, OK201, OK201, OK201, OK201],
    )
    .await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn matrice_post_prix_futur_libre(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    ligne(
        &ctx,
        "post-futur",
        Fixture::Ancien,
        post("2026-09-01", "110.00"),
        [F, OK201, OK201, OK201, OK201],
    )
    .await;
}

/// `POST` passé (mutations M1, M3, M4).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn matrice_post_prix_passe(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    ligne(
        &ctx,
        "post-passe",
        Fixture::Ancien,
        post("2026-06-10", "90.00"),
        [F, PASSE, OK201, PASSE, PASSE],
    )
    .await;
}

/// `POST` à une date déjà portée, **jour ou futur** : 409 pour qui a le droit
/// d'écrire, le refus de rôle pour Consultation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn matrice_post_date_deja_portee_jour_ou_futur(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    // Le jour : l'entrée de création.
    ligne(
        &ctx,
        "pris-jour",
        Fixture::Ancien,
        post("2026-06-15", "1.00"),
        [F, PRIS, PRIS, PRIS, PRIS],
    )
    .await;
    // Le futur : l'entrée 2026-09-01 de la fixture.
    ligne(
        &ctx,
        "pris-futur",
        Fixture::AncienAvecFutur,
        post("2026-09-01", "1.00"),
        [F, PRIS, PRIS, PRIS, PRIS],
    )
    .await;
}

/// `POST` à une date **passée** déjà portée : le droit passe avant la
/// contrainte (F5, étape 6 avant 7) ; l'Admin reçoit le 409.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn matrice_post_date_passee_deja_portee(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    ligne(
        &ctx,
        "pris-passe",
        Fixture::AncienSansEntreeDuJour,
        // L'entrée de création est à 2026-06-14 : une date passée déjà portée.
        post("2026-06-14", "1.00"),
        [F, PASSE, PRIS, PASSE, PASSE],
    )
    .await;
}

/// `PUT` nouveau prix, aucune entrée du jour : l'entrée du jour s'écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn matrice_put_aucune_entree_du_jour(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    ligne(
        &ctx,
        "put-libre",
        Fixture::AncienSansEntreeDuJour,
        put("", "150.00"),
        [F, OK200, OK200, OK200, OK200],
    )
    .await;
    // L'entrée du jour est bien écrite (le Comptable).
    let (id, v) = article(&ctx, "put-libre verif", Fixture::AncienSansEntreeDuJour).await;
    let r = jouer(
        &ctx,
        ctx.token(Who::Comptable),
        id,
        v,
        &put("put-libre verif", "150.00"),
    )
    .await;
    assert_eq!(r.status(), 200);
    let s = snap(&ctx.pool, id).await;
    assert!(
        s.prices.iter().any(|(d, _)| d == "2026-06-15"),
        "entrée du jour écrite : {:?}",
        s.prices
    );
}

/// `PUT` nouveau prix, une entrée du jour existe, article **créé un jour
/// antérieur** (mutations M8, M10, M12).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn matrice_put_entree_du_jour_article_ancien(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    ligne(
        &ctx,
        "put-verrou",
        Fixture::Ancien,
        // Le nom change aussi : un refus ne l'enregistre pas (DP22, M10).
        put("", "150.00"),
        [F, VERROU, OK200, VERROU, VERROU],
    )
    .await;
}

/// `POST /products` puis `PUT` nouveau prix, **même jour** (DP20 ; M14).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn matrice_put_article_cree_aujourdhui(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    ligne(
        &ctx,
        "put-cree",
        Fixture::CreeAujourdhui,
        put("", "150.00"),
        [F, OK200, OK200, OK200, OK200],
    )
    .await;
}

/// `PUT` sans changer le prix (une entrée du jour existe), article ancien
/// (mutation M7 : le verrou testé hors du `if`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn matrice_put_sans_changer_le_prix(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    ligne(
        &ctx,
        "put-meme-prix",
        Fixture::Ancien,
        put("", "100.00"),
        [F, OK200, OK200, OK200, OK200],
    )
    .await;
}

/// `PUT` nouveau prix, **prix futur existant, aucune entrée du jour** (M13).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn matrice_put_prix_futur_seul(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    ligne(
        &ctx,
        "put-futur-seul",
        Fixture::AncienPrixFuturSeul,
        put("", "105.00"),
        [F, OK200, OK200, OK200, OK200],
    )
    .await;
}

/// `DELETE` d'une entrée : réservé à l'Admin connecté (F1 ; M5, M11).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn matrice_delete_une_entree(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    ligne(
        &ctx,
        "delete",
        Fixture::AncienAvecFutur,
        Gesture::Delete,
        [F, F, OK200, CLE_ADMIN, CLE_ADMIN],
    )
    .await;
}

/// Story 70-1b-4 (AC-1, G1) — remplacer l'entrée du jour d'un article **ancien** :
/// ouvert au Comptable et aux clés `read-write`, là où le `PUT` de l'article
/// répond `TODAY_LOCKED` ([`matrice_put_entree_du_jour_article_ancien`]).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn matrice_replace_entree_du_jour(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    ligne(
        &ctx,
        "replace-jour",
        Fixture::AncienAvecFutur,
        replace("2026-06-15", "110.00"),
        [F, OK200, OK200, OK200, OK200],
    )
    .await;
    // Le montant du jour a bien changé, lui seul (le Comptable).
    let (id, v) = article(&ctx, "replace verif", Fixture::AncienAvecFutur).await;
    let r = jouer(
        &ctx,
        ctx.token(Who::Comptable),
        id,
        v,
        &replace("2026-06-15", "110.00"),
    )
    .await;
    assert_eq!(r.status(), 200);
    let body: Value = r.json().await.unwrap();
    assert_eq!(body["unitPrice"], "110.0000", "l'article relu au jour");
    assert_eq!(body["priceDate"], "2026-06-15");
    assert_eq!(
        snap(&ctx.pool, id).await.prices,
        vec![
            ("2026-06-15".to_string(), "110.0000".to_string()),
            ("2026-09-01".to_string(), "130.0000".to_string()),
        ]
    );
}

/// Story 70-1b-4 (AC-2, F3) — une entrée passée ou future ne se remplace pas,
/// Administrateur compris : 409, le rôle passant avant pour Consultation.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn matrice_replace_entree_passee_ou_future(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    for (etiquette, fixture, jour) in [
        (
            "replace-passe",
            Fixture::AncienSansEntreeDuJour,
            "2026-06-14",
        ),
        ("replace-futur", Fixture::AncienAvecFutur, "2026-09-01"),
    ] {
        ligne(
            &ctx,
            etiquette,
            fixture,
            replace(jour, "110.00"),
            [F, PAS_DU_JOUR, PAS_DU_JOUR, PAS_DU_JOUR, PAS_DU_JOUR],
        )
        .await;
    }
}

/// Story 70-1b-4 (AC-3) — le jour est celui de **Zurich** : à 23:30 UTC le
/// 2026-01-15, l'entrée du 16 se remplace, celle du 15 non.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn zurich_replace_hiver(pool: MySqlPool) {
    let ctx = spawn(pool, Utc.with_ymd_and_hms(2026, 1, 15, 23, 30, 0).unwrap()).await;
    for (jour, attendu) in [("2026-01-15", PAS_DU_JOUR), ("2026-01-16", OK200)] {
        let (id, v) = article(&ctx, &format!("zurich-replace {jour}"), Fixture::Ancien).await;
        deplacer_entree_vers(&ctx, id, jour).await;
        let r = jouer(
            &ctx,
            ctx.token(Who::Comptable),
            id,
            v,
            &replace(jour, "99.00"),
        )
        .await;
        let (st, c) = code_de(r).await;
        assert_eq!((st, c.as_str()), attendu, "entrée du {jour}");
    }
}

/// Story 70-1b-4 (AC-5, F4 ; mutation M4) — l'audit porte l'ancien montant, le
/// nouveau, et l'auteur : la clé, s'il y en a une.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn audit_du_remplacement_porte_les_deux_montants(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    for (who, acteur) in [(Who::Comptable, "user"), (Who::CleComptable, "api_key")] {
        let (id, v) = article(&ctx, &format!("audit-replace {who:?}"), Fixture::Ancien).await;
        let r = jouer(
            &ctx,
            ctx.token(who),
            id,
            v,
            &replace("2026-06-15", "110.25"),
        )
        .await;
        assert_eq!(r.status(), 200, "{who:?}");
        let lignes: Vec<(String, bool, Value)> = sqlx::query_as(
            "SELECT actor_type, actor_api_key_id IS NOT NULL, details_json FROM audit_log \
             WHERE entity_type = 'product' AND entity_id = ? AND action = 'product.price_replaced'",
        )
        .bind(id)
        .fetch_all(&ctx.pool)
        .await
        .unwrap();
        assert_eq!(
            lignes,
            vec![(
                acteur.to_string(),
                who == Who::CleComptable,
                json!({
                    "validFrom": "2026-06-15",
                    "previousUnitPrice": "100.0000",
                    "unitPrice": "110.25",
                }),
            )],
            "{who:?}"
        );
    }
}

/// Story 70-1b-4 (AC-5) — l'audit est dans la transaction : s'il échoue
/// (déclencheur sur cette seule action), le remplacement est annulé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn remplacement_annule_si_l_audit_echoue(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    let (id, v) = article(&ctx, "audit-echec", Fixture::Ancien).await;
    let avant = snap(&ctx.pool, id).await;
    sqlx::raw_sql(
        "CREATE TRIGGER echec_injecte BEFORE INSERT ON audit_log FOR EACH ROW \
         BEGIN IF NEW.action = 'product.price_replaced' THEN \
         SIGNAL SQLSTATE '45000' SET MESSAGE_TEXT = 'échec injecté'; END IF; END",
    )
    .execute(&ctx.pool)
    .await
    .unwrap();
    let r = jouer(
        &ctx,
        ctx.token(Who::Comptable),
        id,
        v,
        &replace("2026-06-15", "110.00"),
    )
    .await;
    assert_eq!(r.status(), 500);
    assert_eq!(snap(&ctx.pool, id).await, avant, "rien n'est écrit");
}

/// Une clé `read` reçoit `API_KEY_READ_ONLY` sur tout geste d'écriture, le
/// `DELETE` et le remplacement (70-1b-4) compris (F5, étape 1) ; rien n'est écrit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cle_read_refusee_sur_les_quatre_gestes(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    let (id, v) = article(&ctx, "cle-read", Fixture::AncienAvecFutur).await;
    let avant = snap(&ctx.pool, id).await;
    for g in [
        post("2026-10-01", "1.00"),
        put("cle-read", "150.00"),
        Gesture::Delete,
        replace("2026-06-15", "150.00"),
    ] {
        let r = jouer(&ctx, &ctx.key_read, id, v, &g).await;
        assert_eq!(code_de(r).await, (403, "API_KEY_READ_ONLY".to_string()));
    }
    assert_eq!(snap(&ctx.pool, id).await, avant);
}

/// `GET …/prices` reste lisible par Consultation (AC-1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn consultation_lit_l_historique(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    let (id, _) = article(&ctx, "lecture", Fixture::Ancien).await;
    let r = ctx
        .send(
            reqwest::Method::GET,
            ctx.token(Who::Consultation),
            &format!("/api/v1/products/{id}/prices"),
            None,
        )
        .await;
    assert_eq!(r.status(), 200);
}

/// F7 : les gestes permis écrivent leur audit (`actor_type = api_key` pour une
/// clé depuis la 110-2 de main, `user` sinon) ; un refus n'en écrit aucun
/// (déjà couvert par le snapshot de [`ligne`]).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn audit_des_gestes_permis(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    for who in [Who::Comptable, Who::CleComptable, Who::Admin] {
        let (id, v) = article(&ctx, &format!("audit {who:?}"), Fixture::AncienAvecFutur).await;
        let r = jouer(&ctx, ctx.token(who), id, v, &post("2026-10-01", "140.00")).await;
        assert_eq!(r.status(), 201, "{who:?}");
        let (n, actor): (i64, String) = sqlx::query_as(
            "SELECT COUNT(*), MIN(actor_type) FROM audit_log \
             WHERE entity_type = 'product' AND entity_id = ? AND action = 'product.price_added' \
             AND JSON_UNQUOTE(JSON_EXTRACT(details_json, '$.validFrom')) = '2026-10-01'",
        )
        .bind(id)
        .fetch_one(&ctx.pool)
        .await
        .unwrap();
        assert_eq!(n, 1, "{who:?} : un audit product.price_added");
        let attendu = if matches!(who, Who::CleComptable) {
            "api_key"
        } else {
            "user"
        };
        assert_eq!(actor, attendu, "{who:?} : actor_type (110-2)");
    }
    // `product.updated` avec `priceEntry`, et `product.price_removed` (Admin).
    let (id, v) = article(&ctx, "audit put", Fixture::AncienSansEntreeDuJour).await;
    let r = jouer(
        &ctx,
        ctx.token(Who::Comptable),
        id,
        v,
        &put("audit put", "150.00"),
    )
    .await;
    assert_eq!(r.status(), 200);
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'product' AND entity_id = ? \
         AND action = 'product.updated' \
         AND JSON_EXTRACT(details_json, '$.priceEntry') IS NOT NULL",
    )
    .bind(id)
    .fetch_one(&ctx.pool)
    .await
    .unwrap();
    assert_eq!(n, 1, "product.updated avec priceEntry");
    let (id, v) = article(&ctx, "audit delete", Fixture::AncienAvecFutur).await;
    let r = jouer(&ctx, ctx.token(Who::Admin), id, v, &Gesture::Delete).await;
    assert_eq!(r.status(), 200);
    let n: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE entity_type = 'product' AND entity_id = ? \
         AND action = 'product.price_removed'",
    )
    .bind(id)
    .fetch_one(&ctx.pool)
    .await
    .unwrap();
    assert_eq!(n, 1, "product.price_removed");
}

// ---------------------------------------------------------------------------
// AC-3 — le jour de Zurich
// ---------------------------------------------------------------------------

/// Hiver : 23:30 UTC le 2026-01-15 = 00:30 le 2026-01-16 à Zurich. `validFrom`
/// = 15 est **passé** (refusé au Comptable), = 16 est **le jour** (permis).
/// Été : 22:30 UTC le 2026-06-15 = 00:30 le 16 (mutation M9, site du `POST`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn zurich_post_hiver(pool: MySqlPool) {
    let ctx = spawn(pool, Utc.with_ymd_and_hms(2026, 1, 15, 23, 30, 0).unwrap()).await;
    zurich_post(&ctx, "2026-01-15", "2026-01-16", "2026-01-14").await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn zurich_post_ete(pool: MySqlPool) {
    let ctx = spawn(pool, Utc.with_ymd_and_hms(2026, 6, 15, 22, 30, 0).unwrap()).await;
    zurich_post(&ctx, "2026-06-15", "2026-06-16", "2026-06-14").await;
}

/// `passe` = le jour UTC (passé à Zurich), `jour` = le jour de Zurich,
/// `veille` = où la création est déplacée pour libérer le jour.
async fn zurich_post(ctx: &Ctx, passe: &str, jour: &str, veille: &str) {
    for (valid_from, attendu) in [(passe, PASSE), (jour, OK201)] {
        let (id, v) = article(ctx, &format!("zurich-post {valid_from}"), Fixture::Ancien).await;
        deplacer_entree_vers(ctx, id, veille).await;
        let r = jouer(
            ctx,
            ctx.token(Who::Comptable),
            id,
            v,
            &post(valid_from, "99.00"),
        )
        .await;
        let (st, c) = code_de(r).await;
        assert_eq!((st, c.as_str()), attendu, "validFrom {valid_from}");
    }
}

/// `PUT` à la frontière (mutation M9, site du `PUT`) : la création a lieu au
/// jour de Zurich (l'entrée de création est datée du jour de Zurich) ; article
/// créé la veille (J-1 12:00 UTC) → verrou du jour.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn zurich_put_hiver_article_ancien(pool: MySqlPool) {
    let ctx = spawn(pool, Utc.with_ymd_and_hms(2026, 1, 15, 23, 30, 0).unwrap()).await;
    zurich_put(&ctx, "2026-01-14 12:00:00", "2026-01-16", VERROU).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn zurich_put_ete_article_ancien(pool: MySqlPool) {
    let ctx = spawn(pool, Utc.with_ymd_and_hms(2026, 6, 15, 22, 30, 0).unwrap()).await;
    zurich_put(&ctx, "2026-06-14 12:00:00", "2026-06-16", VERROU).await;
}

/// Frontière de `created_at` (M15) — les quatre cas de l'AC-3. Les cas à 200
/// tuent M15 (`created_at.date()` : le jour UTC *J*, l'horloge est au *J*+1 de
/// Zurich) ; ceux à 403 fixent la borne basse.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn zurich_created_at_hiver_aujourdhui(pool: MySqlPool) {
    let ctx = spawn(pool, Utc.with_ymd_and_hms(2026, 1, 15, 23, 30, 0).unwrap()).await;
    zurich_put(&ctx, "2026-01-15 23:15:00", "2026-01-16", OK200).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn zurich_created_at_hiver_hier(pool: MySqlPool) {
    let ctx = spawn(pool, Utc.with_ymd_and_hms(2026, 1, 15, 23, 30, 0).unwrap()).await;
    zurich_put(&ctx, "2026-01-15 22:45:00", "2026-01-16", VERROU).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn zurich_created_at_ete_aujourdhui(pool: MySqlPool) {
    let ctx = spawn(pool, Utc.with_ymd_and_hms(2026, 6, 15, 22, 30, 0).unwrap()).await;
    zurich_put(&ctx, "2026-06-15 22:15:00", "2026-06-16", OK200).await;
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn zurich_created_at_ete_hier(pool: MySqlPool) {
    let ctx = spawn(pool, Utc.with_ymd_and_hms(2026, 6, 15, 22, 30, 0).unwrap()).await;
    zurich_put(&ctx, "2026-06-15 21:45:00", "2026-06-16", VERROU).await;
}

/// Un Comptable change le prix d'un article dont `created_at` (UTC) est donné ;
/// l'entrée de création est au jour de Zurich (une entrée du jour existe).
async fn zurich_put(ctx: &Ctx, created_at: &str, jour_zurich: &str, attendu: Expect) {
    let (id, v) = article(ctx, "zurich-put", Fixture::Ancien).await;
    sqlx::query("UPDATE products SET created_at = ? WHERE id = ?")
        .bind(created_at)
        .bind(id)
        .execute(&ctx.pool)
        .await
        .unwrap();
    let avant = snap(&ctx.pool, id).await;
    assert!(
        avant.prices.iter().any(|(d, _)| d.as_str() == jour_zurich),
        "montage : une entrée du jour de Zurich ({jour_zurich}) existe : {:?}",
        avant.prices
    );
    let r = jouer(
        ctx,
        ctx.token(Who::Comptable),
        id,
        v,
        &put("zurich-put", "150.00"),
    )
    .await;
    let (st, c) = code_de(r).await;
    assert_eq!((st, c.as_str()), attendu, "created_at {created_at}");
    if attendu.0 >= 400 {
        assert_eq!(snap(&ctx.pool, id).await, avant, "rien n'est écrit");
    }
}

// ---------------------------------------------------------------------------
// AC-4 — l'ordre des contrôles (F5), un test par paire
// ---------------------------------------------------------------------------

/// Article d'une autre société + date passée → 404 (le 404 passe en premier).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ordre_autre_societe_avant_le_droit(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    let autre: i64 = sqlx::query("INSERT INTO companies (name, address, org_type, accounting_language, instance_language) VALUES ('Autre', 'x', 'Independant', 'FR', 'FR')")
        .execute(&ctx.pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
    assert_ne!(autre, ctx.company_id);
    let pid = sqlx::query("INSERT INTO products (company_id, name, unit_price, vat_rate) VALUES (?, 'Etranger', 10, 8.1)")
        .bind(autre)
        .execute(&ctx.pool)
        .await
        .unwrap()
        .last_insert_id() as i64;
    sqlx::query("INSERT INTO product_prices (product_id, valid_from, unit_price) VALUES (?, '2026-06-15', 10)")
        .bind(pid)
        .execute(&ctx.pool)
        .await
        .unwrap();
    let r = jouer(
        &ctx,
        ctx.token(Who::Comptable),
        pid,
        1,
        &post("2026-06-01", "1.00"),
    )
    .await;
    assert_eq!(code_de(r).await, (404, "NOT_FOUND".to_string()));
}

/// Archivé + date passée → 409 `ILLEGAL_STATE_TRANSITION`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ordre_archive_avant_le_droit(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    let (id, v) = article(&ctx, "ordre-archive", Fixture::Ancien).await;
    ctx.admin_json(
        reqwest::Method::PUT,
        &format!("/api/v1/products/{id}/archive"),
        json!({ "version": v }),
    )
    .await;
    let v = version_de(&ctx.pool, id).await;
    let r = jouer(
        &ctx,
        ctx.token(Who::Comptable),
        id,
        v,
        &post("2026-06-01", "1.00"),
    )
    .await;
    assert_eq!(
        code_de(r).await,
        (409, "ILLEGAL_STATE_TRANSITION".to_string())
    );
}

/// `version` périmée + date passée → 409 `OPTIMISTIC_LOCK_CONFLICT`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ordre_version_avant_le_droit(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    let (id, v) = article(&ctx, "ordre-version", Fixture::Ancien).await;
    let r = jouer(
        &ctx,
        ctx.token(Who::Comptable),
        id,
        v + 5,
        &post("2026-06-01", "1.00"),
    )
    .await;
    assert_eq!(
        code_de(r).await,
        (409, "OPTIMISTIC_LOCK_CONFLICT".to_string())
    );
}

/// `PUT` entrée du jour + compte de produit invalide → l'erreur de compte.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ordre_put_compte_avant_le_verrou_du_jour(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    let (id, v) = article(&ctx, "ordre-compte", Fixture::Ancien).await;
    let r = ctx
        .send(
            reqwest::Method::PUT,
            ctx.token(Who::Comptable),
            &format!("/api/v1/products/{id}"),
            Some(json!({
                "name": "ordre-compte", "unitPrice": "150.00", "vatRate": "8.10",
                "version": v, "defaultRevenueAccountId": 987654321
            })),
        )
        .await;
    assert_eq!(
        code_de(r).await,
        (400, "PRODUCT_REVENUE_ACCOUNT_INVALID".to_string())
    );
}

/// `PUT` entrée du jour + `version` périmée → `OPTIMISTIC_LOCK_CONFLICT`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ordre_put_version_avant_le_verrou_du_jour(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    let (id, v) = article(&ctx, "ordre-put-version", Fixture::Ancien).await;
    let r = jouer(
        &ctx,
        ctx.token(Who::Comptable),
        id,
        v + 5,
        &put("ordre-put-version", "150.00"),
    )
    .await;
    assert_eq!(
        code_de(r).await,
        (409, "OPTIMISTIC_LOCK_CONFLICT".to_string())
    );
}

/// `DELETE` par un Comptable d'un `priceId` inexistant → 403 (non 404) : le
/// rôle de la route passe avant tout (F5, étape 1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn ordre_delete_role_avant_l_existence(pool: MySqlPool) {
    let ctx = spawn(pool, instant_defaut()).await;
    let (id, v) = article(&ctx, "ordre-delete", Fixture::Ancien).await;
    let r = ctx
        .send(
            reqwest::Method::DELETE,
            ctx.token(Who::Comptable),
            &format!("/api/v1/products/{id}/prices/999999999?version={v}"),
            None,
        )
        .await;
    assert_eq!(code_de(r).await, (403, "FORBIDDEN".to_string()));
}
