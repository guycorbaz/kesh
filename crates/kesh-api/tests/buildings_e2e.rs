//! Story 80-4a (#223) — les immeubles et leurs objets à travers la frontière
//! HTTP : routes, noms JSON, droits et clés d'API, refus avec leur code et leurs
//! `details`, isolation par société, audit de chaque action, rejeu sur
//! interblocage.
//!
//! Harnais repris de `leases_e2e.rs` (JWT forgé, serveur éphémère).

mod common;

use std::net::SocketAddr;
use std::path::Path;
use std::sync::Arc;

use chrono::{TimeDelta, Utc};
use common::capture_rejeu::CaptureRejeu;
use common::interblocage::transaction_lourde;
use jsonwebtoken::{Algorithm, EncodingKey, Header};
use kesh_api::auth::jwt::Claims;
use kesh_api::config::Config;
use kesh_api::{AppState, build_router};
use kesh_db::test_fixtures::{
    SeededCompany, attendre_une_requete_en_cours, seed_accounting_company,
};
use serde_json::{Value, json};
use sqlx::MySqlPool;

const TEST_JWT_SECRET: &[u8] = b"test-secret-32-bytes-minimum-test-secret-padding";

// ============================================================
// Harnais
// ============================================================

struct TestApp {
    base_url: String,
    client: reqwest::Client,
}

fn test_config() -> Config {
    Config::from_fields_for_test(
        "mysql://test:test@localhost:3306/test".to_string(),
        "admin".to_string(),
        "e2e-test-admin-password".to_string(),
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
    kesh_api::errors::init_error_i18n(i18n.clone(), config.locale);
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
    TestApp {
        base_url: format!("http://{addr}"),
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

struct Ctx {
    app: TestApp,
    /// Jeton de l'administrateur.
    jwt: String,
    s: SeededCompany,
}

async fn monter(pool: &MySqlPool) -> Ctx {
    let s = seed_accounting_company(pool).await.unwrap();
    let app = spawn_app(pool.clone()).await;
    let jwt = forge_jwt(s.admin_user_id, "Admin", s.company_id);
    Ctx { app, jwt, s }
}

async fn envoyer_avec(
    ctx: &Ctx,
    jeton: &str,
    methode: &str,
    chemin: &str,
    corps: Option<Value>,
) -> (u16, Value) {
    let mut req = ctx
        .app
        .client
        .request(
            methode.parse().unwrap(),
            format!("{}/api/v1{chemin}", ctx.app.base_url),
        )
        .bearer_auth(jeton);
    if let Some(c) = corps {
        req = req.json(&c);
    }
    let resp = req.send().await.unwrap();
    let status = resp.status().as_u16();
    (status, resp.json().await.unwrap_or(Value::Null))
}

async fn envoyer(ctx: &Ctx, methode: &str, chemin: &str, corps: Value) -> (u16, Value) {
    let corps = (!corps.is_null()).then_some(corps);
    envoyer_avec(ctx, &ctx.jwt, methode, chemin, corps).await
}

async fn lire(ctx: &Ctx, chemin: &str) -> Value {
    let (st, b) = envoyer(ctx, "GET", chemin, Value::Null).await;
    assert_eq!(st, 200, "{chemin} : {b}");
    b
}

/// Crée par `POST` et rend le corps, `201` exigé.
async fn creer(ctx: &Ctx, chemin: &str, corps: Value) -> Value {
    let (st, b) = envoyer(ctx, "POST", chemin, corps).await;
    assert_eq!(st, 201, "{chemin} : {b}");
    b
}

/// Un immeuble et un objet, tous deux en version 1.
async fn immeuble_et_objet(ctx: &Ctx) -> (i64, i64) {
    let b = creer(ctx, "/buildings", json!({ "name": "Lac 4" })).await;
    let b = b["id"].as_i64().unwrap();
    let u = creer(
        ctx,
        &format!("/buildings/{b}/units"),
        json!({ "label": "Rez" }),
    )
    .await;
    (b, u["id"].as_i64().unwrap())
}

#[track_caller]
fn refus(reponse: (u16, Value), statut: u16, code: &str, details: Value) {
    let (st, b) = reponse;
    assert_eq!(
        (st, &b["error"]["code"], &b["error"]["details"]),
        (statut, &json!(code), &details),
        "{b}"
    );
    assert!(!b["error"]["message"].as_str().unwrap().is_empty());
}

/// Les clés d'un objet JSON, triées.
fn cles(v: &Value) -> Vec<&str> {
    let mut k: Vec<&str> = v.as_object().unwrap().keys().map(String::as_str).collect();
    k.sort_unstable();
    k
}

/// AC-12 — chaque route, son statut, ses noms JSON et ses mesures en chaînes.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn cycle_de_vie_par_les_routes(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let b = creer(
        &ctx,
        "/buildings",
        json!({ "name": "  Lac 4 ", "address": "Rue du Lac 4" }),
    )
    .await;
    assert_eq!(
        cles(&b),
        [
            "active",
            "address",
            "createdAt",
            "id",
            "name",
            "unitCount",
            "updatedAt",
            "version"
        ]
    );
    assert_eq!(b["name"], "Lac 4", "blancs de bord retirés");
    assert_eq!(b["unitCount"], 0);
    let id = b["id"].as_i64().unwrap();
    let objets = format!("/buildings/{id}/units");
    let u = creer(
        &ctx,
        &objets,
        json!({ "label": "Rez", "usage": "commercial", "description": "deux places de parc",
                "floorArea": "85.500", "volume": "213.75" }),
    )
    .await;
    assert_eq!(
        cles(&u),
        [
            "active",
            "building",
            "createdAt",
            "description",
            "floorArea",
            "id",
            "label",
            "updatedAt",
            "usage",
            "version",
            "volume"
        ]
    );
    assert_eq!(
        u["building"],
        json!({ "id": id, "name": "Lac 4", "active": true })
    );
    assert_eq!(
        (&u["usage"], &u["floorArea"], &u["volume"]),
        (&json!("commercial"), &json!("85.50"), &json!("213.75"))
    );
    let vide = creer(
        &ctx,
        &objets,
        json!({ "label": "Cave", "usage": null, "description": " ", "floorArea": null }),
    )
    .await;
    assert_eq!(vide["usage"], "dwelling");
    for champ in ["description", "floorArea", "volume"] {
        assert!(vide[champ].is_null(), "{champ} : {vide}");
    }

    // La fiche : les champs de la liste et ses objets, triés par libellé.
    let fiche = lire(&ctx, &format!("/buildings/{id}")).await;
    assert_eq!(fiche["unitCount"], 2);
    assert_eq!(fiche["units"], json!([vide, u]));

    // PUT : remplace tout ; un corps identique n'écrit rien.
    let uid = u["id"].as_i64().unwrap();
    let chemin_u = format!("/building-units/{uid}");
    let chemin_b = format!("/buildings/{id}");
    let (st, u2) = envoyer(
        &ctx,
        "PUT",
        &chemin_u,
        json!({ "label": "Rez gauche", "floorArea": "90", "version": 1 }),
    )
    .await;
    assert_eq!(st, 200, "{u2}");
    assert_eq!(
        (
            &u2["usage"],
            &u2["floorArea"],
            &u2["volume"],
            &u2["version"]
        ),
        (&json!("dwelling"), &json!("90.00"), &Value::Null, &json!(2))
    );
    let (st, b2) = envoyer(
        &ctx,
        "PUT",
        &chemin_b,
        json!({ "name": "Lac 4", "address": "Rue du Lac 4", "version": 1 }),
    )
    .await;
    assert_eq!(
        (st, &b2["version"], &b2["unitCount"]),
        (200, &json!(1), &json!(2))
    );
    let (_, b2) = envoyer(
        &ctx,
        "PUT",
        &chemin_b,
        json!({ "name": "Lac 4", "version": 1 }),
    )
    .await;
    assert_eq!((&b2["version"], &b2["address"]), (&json!(2), &Value::Null));

    // Archivage, listes, réactivation.
    let (st, u3) = envoyer(
        &ctx,
        "PUT",
        &format!("{chemin_u}/archive"),
        json!({ "version": 2 }),
    )
    .await;
    assert_eq!((st, &u3["active"]), (200, &json!(false)));
    let compte = |v: &Value| v.as_array().unwrap().len();
    assert_eq!(compte(&lire(&ctx, "/building-units").await), 2);
    let dispo = lire(&ctx, "/building-units?available=true").await;
    assert_eq!(dispo, json!([vide]));
    let (st, u4) = envoyer(
        &ctx,
        "PUT",
        &format!("{chemin_u}/reactivate"),
        json!({ "version": 3 }),
    )
    .await;
    assert_eq!((st, &u4["active"]), (200, &json!(true)));

    let (st, b3) = envoyer(
        &ctx,
        "PUT",
        &format!("{chemin_b}/archive"),
        json!({ "version": 2 }),
    )
    .await;
    assert_eq!((st, &b3["active"]), (200, &json!(false)));
    assert_eq!(compte(&lire(&ctx, "/buildings").await), 0);
    assert_eq!(
        lire(&ctx, "/buildings?includeArchived=true").await,
        json!([b3])
    );
    assert_eq!(
        compte(&lire(&ctx, "/building-units?available=true").await),
        0
    );
    let fiche = lire(&ctx, &chemin_b).await;
    assert_eq!(
        fiche["units"][1]["active"], true,
        "ses objets gardent leur état"
    );
    let (st, b4) = envoyer(
        &ctx,
        "PUT",
        &format!("{chemin_b}/reactivate"),
        json!({ "version": 3 }),
    )
    .await;
    assert_eq!((st, &b4["active"]), (200, &json!(true)));

    // Effacement : les objets, puis l'immeuble.
    for (chemin, version) in [
        (chemin_u.clone(), 4),
        (format!("/building-units/{}", vide["id"]), 1),
        (chemin_b.clone(), 4),
    ] {
        let r = envoyer(&ctx, "DELETE", &chemin, json!({ "version": version })).await;
        assert_eq!(r, (204, Value::Null), "{chemin}");
    }
    let (st, _) = envoyer(&ctx, "GET", &chemin_b, Value::Null).await;
    assert_eq!(st, 404);

    // Chaque geste a sa trace, et une seule ; le `PUT` sans changement, aucune.
    let traces: Vec<(String, String, Value)> = sqlx::query_as(
        "SELECT entity_type, action, details_json FROM audit_log \
         WHERE entity_type LIKE 'building%' ORDER BY id",
    )
    .fetch_all(&pool)
    .await
    .unwrap();
    let actions: Vec<(&str, &str)> = traces
        .iter()
        .map(|(e, a, _)| (e.as_str(), a.as_str()))
        .collect();
    assert_eq!(
        actions,
        [
            ("building", "building.created"),
            ("building_unit", "building_unit.created"),
            ("building_unit", "building_unit.created"),
            ("building_unit", "building_unit.updated"),
            ("building", "building.updated"),
            ("building_unit", "building_unit.archived"),
            ("building_unit", "building_unit.reactivated"),
            ("building", "building.archived"),
            ("building", "building.reactivated"),
            ("building_unit", "building_unit.deleted"),
            ("building_unit", "building_unit.deleted"),
            ("building", "building.deleted"),
        ]
    );
    let modif = &traces[3].2;
    assert_eq!(modif["before"]["label"], "Rez");
    assert_eq!(modif["after"]["label"], "Rez gauche");
    assert_eq!(modif["after"]["buildingName"], "Lac 4");
    assert_eq!(traces[9].2["label"], "Rez gauche", "l'effacé reste lisible");
}

/// AC-6 — chaque champ hors bornes rend son code et son nom, à la création comme
/// à la modification.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn champ_hors_bornes_rend_son_code_et_son_champ(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (b, u) = immeuble_et_objet(&ctx).await;
    for (corps, champ) in [
        (json!({ "name": "  " }), "name"),
        (json!({ "name": "a".repeat(151) }), "name"),
        (
            json!({ "name": "A", "address": "a".repeat(501) }),
            "address",
        ),
    ] {
        let attendu = json!({ "field": champ });
        let r = envoyer(&ctx, "POST", "/buildings", corps.clone()).await;
        refus(r, 400, "BUILDING_FIELD_INVALID", attendu.clone());
        let mut put = corps;
        put["version"] = json!(1);
        let r = envoyer(&ctx, "PUT", &format!("/buildings/{b}"), put).await;
        refus(r, 400, "BUILDING_FIELD_INVALID", attendu);
    }
    for (corps, champ) in [
        (json!({ "label": "" }), "label"),
        (json!({ "label": "A", "usage": "Dwelling" }), "usage"),
        (
            json!({ "label": "A", "description": "a".repeat(501) }),
            "description",
        ),
        (json!({ "label": "A", "floorArea": "0" }), "floorArea"),
        (json!({ "label": "A", "floorArea": "85.505" }), "floorArea"),
        (json!({ "label": "A", "volume": "100000000" }), "volume"),
    ] {
        let attendu = json!({ "field": champ });
        let r = envoyer(
            &ctx,
            "POST",
            &format!("/buildings/{b}/units"),
            corps.clone(),
        )
        .await;
        refus(r, 400, "BUILDING_UNIT_FIELD_INVALID", attendu.clone());
        let mut put = corps;
        put["version"] = json!(1);
        let r = envoyer(&ctx, "PUT", &format!("/building-units/{u}"), put).await;
        refus(r, 400, "BUILDING_UNIT_FIELD_INVALID", attendu);
    }
}

/// AC-7, AC-9 à AC-11 — les refus du dépôt, avec leur code et leurs `details`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn refus_du_depot(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (b, u) = immeuble_et_objet(&ctx).await;
    let (cb, cu) = (format!("/buildings/{b}"), format!("/building-units/{u}"));
    let v = |n: i64| json!({ "version": n });
    let vide = || json!({});
    macro_rules! refuse {
        ($m:literal, $chemin:expr, $corps:expr, $st:literal, $code:literal, $details:expr) => {
            refus(
                envoyer(&ctx, $m, &$chemin, $corps).await,
                $st,
                $code,
                $details,
            )
        };
    }
    let nom = json!({ "field": "name" });
    let libelle = json!({ "field": "label" });
    refuse!(
        "POST",
        "/buildings",
        json!({ "name": "LAC 4" }),
        409,
        "BUILDING_NAME_TAKEN",
        nom
    );
    refuse!(
        "POST",
        format!("{cb}/units"),
        json!({ "label": "réz" }),
        409,
        "BUILDING_UNIT_LABEL_TAKEN",
        libelle
    );
    refuse!(
        "DELETE",
        cb,
        v(1),
        409,
        "BUILDING_IN_USE",
        json!({ "unitCount": 1 })
    );
    refuse!(
        "PUT",
        format!("{cb}/reactivate"),
        v(1),
        409,
        "BUILDING_NOT_ARCHIVED",
        vide()
    );
    refuse!(
        "PUT",
        format!("{cu}/reactivate"),
        v(1),
        409,
        "BUILDING_UNIT_NOT_ARCHIVED",
        vide()
    );

    // Version périmée, même à corps identique.
    for (m, chemin, corps) in [
        ("PUT", cb.clone(), json!({ "name": "Lac 4", "version": 9 })),
        ("PUT", cu.clone(), json!({ "label": "Rez", "version": 9 })),
        ("PUT", format!("{cb}/archive"), v(9)),
        ("PUT", format!("{cu}/archive"), v(9)),
        ("DELETE", cb.clone(), v(9)),
        ("DELETE", cu.clone(), v(9)),
    ] {
        let (st, r) = envoyer(&ctx, m, &chemin, corps).await;
        assert_eq!(
            (st, &r["error"]["code"]),
            (409, &json!("OPTIMISTIC_LOCK_CONFLICT")),
            "{m} {chemin}"
        );
    }

    let (st, _) = envoyer(&ctx, "PUT", &format!("{cu}/archive"), v(1)).await;
    assert_eq!(st, 200);
    let put_u = json!({ "label": "X", "version": 2 });
    refuse!(
        "PUT",
        cu,
        put_u.clone(),
        409,
        "BUILDING_UNIT_ARCHIVED",
        vide()
    );
    refuse!(
        "PUT",
        format!("{cu}/archive"),
        v(2),
        409,
        "BUILDING_UNIT_ARCHIVED",
        vide()
    );

    let (st, _) = envoyer(&ctx, "PUT", &format!("{cb}/archive"), v(1)).await;
    assert_eq!(st, 200);
    let put_b = json!({ "name": "X", "version": 2 });
    refuse!("PUT", cb, put_b, 409, "BUILDING_ARCHIVED", vide());
    refuse!(
        "PUT",
        format!("{cb}/archive"),
        v(2),
        409,
        "BUILDING_ARCHIVED",
        vide()
    );
    refuse!("PUT", cu, put_u, 409, "BUILDING_ARCHIVED", vide());
    refuse!(
        "PUT",
        format!("{cu}/reactivate"),
        v(2),
        409,
        "BUILDING_ARCHIVED",
        vide()
    );
    refuse!(
        "POST",
        format!("{cb}/units"),
        json!({ "label": "Neuf" }),
        409,
        "BUILDING_ARCHIVED",
        vide()
    );
}

/// Corps illisible ou incomplet → `400 VALIDATION_ERROR`, jamais le 422 d'Axum.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn corps_illisible_rend_400_validation_error(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (b, u) = immeuble_et_objet(&ctx).await;
    for (m, chemin, corps) in [
        ("POST", "/buildings".to_string(), json!({ "address": "x" })),
        (
            "PUT",
            format!("/buildings/{b}"),
            json!({ "name": "sans version" }),
        ),
        ("PUT", format!("/buildings/{b}/archive"), json!({})),
        ("DELETE", format!("/buildings/{b}"), json!({})),
        ("DELETE", format!("/buildings/{b}"), Value::Null),
        (
            "POST",
            format!("/buildings/{b}/units"),
            json!({ "label": "A", "floorArea": "grande" }),
        ),
        (
            "PUT",
            format!("/building-units/{u}"),
            json!({ "label": "sans version" }),
        ),
        (
            "PUT",
            format!("/building-units/{u}/reactivate"),
            json!({ "version": "un" }),
        ),
        ("DELETE", format!("/building-units/{u}"), json!([])),
    ] {
        let (st, r) = envoyer(&ctx, m, &chemin, corps.clone()).await;
        assert_eq!(
            (st, &r["error"]["code"]),
            (400, &json!("VALIDATION_ERROR")),
            "{m} {chemin} {corps} : {r}"
        );
    }
}

/// Un paramètre de requête illisible, vide ou répété rend un `400` JSON, et non
/// le rejet en texte d'Axum.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn parametre_illisible_rend_400_validation_error(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    for chemin in [
        "/buildings?includeArchived=oui",
        "/buildings?includeArchived=",
        "/buildings?includeArchived=true&includeArchived=false",
        "/building-units?available=oui",
        "/building-units?available=",
        "/building-units?available=true&available=false",
    ] {
        let (st, r) = envoyer(&ctx, "GET", chemin, Value::Null).await;
        assert_eq!(
            (st, &r["error"]["code"]),
            (400, &json!("VALIDATION_ERROR")),
            "{chemin} : {r}"
        );
        let parametre = chemin.split(['?', '=']).nth(1).unwrap();
        let message = r["error"]["message"].as_str().unwrap();
        assert!(message.contains(parametre), "{chemin} : {message}");
    }
}

/// Toutes les écritures, sur l'immeuble `b` et l'objet `u`.
fn ecritures(b: i64, u: i64) -> Vec<(&'static str, String, Value)> {
    let v = json!({ "version": 1 });
    vec![
        ("POST", "/buildings".into(), json!({ "name": "Neuf" })),
        (
            "PUT",
            format!("/buildings/{b}"),
            json!({ "name": "X", "version": 1 }),
        ),
        ("PUT", format!("/buildings/{b}/archive"), v.clone()),
        ("PUT", format!("/buildings/{b}/reactivate"), v.clone()),
        ("DELETE", format!("/buildings/{b}"), v.clone()),
        (
            "POST",
            format!("/buildings/{b}/units"),
            json!({ "label": "Neuf" }),
        ),
        (
            "PUT",
            format!("/building-units/{u}"),
            json!({ "label": "X", "version": 1 }),
        ),
        ("PUT", format!("/building-units/{u}/archive"), v.clone()),
        ("PUT", format!("/building-units/{u}/reactivate"), v.clone()),
        ("DELETE", format!("/building-units/{u}"), v),
    ]
}

/// AC-12 — Consultation lit et n'écrit pas ; une clé en lecture seule non plus ;
/// Comptable et clé d'écriture font tout, et l'audit porte la clé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn droits_et_cles_d_api(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (b, u) = immeuble_et_objet(&ctx).await;
    let lectures = [
        "/buildings".to_string(),
        format!("/buildings/{b}"),
        "/building-units".to_string(),
    ];
    let consultation = forge_jwt(ctx.s.admin_user_id, "Consultation", ctx.s.company_id);
    let comptable = forge_jwt(ctx.s.admin_user_id, "Comptable", ctx.s.company_id);
    let (_, lecture) = common::audit_traces::create_key_via_http(
        &ctx.app.client,
        &ctx.app.base_url,
        &ctx.jwt,
        "lecture",
        "read",
    )
    .await;
    let (cle_id, ecriture) = common::audit_traces::create_key_via_http(
        &ctx.app.client,
        &ctx.app.base_url,
        &ctx.jwt,
        "écriture",
        "read-write",
    )
    .await;
    for jeton in [&consultation, &comptable, &lecture, &ecriture] {
        for chemin in &lectures {
            let (st, r) = envoyer_avec(&ctx, jeton, "GET", chemin, None).await;
            assert_eq!(st, 200, "{chemin} : {r}");
        }
    }
    for (m, chemin, corps) in ecritures(b, u) {
        let (st, _) = envoyer_avec(&ctx, &consultation, m, &chemin, Some(corps.clone())).await;
        assert_eq!(st, 403, "Consultation, {m} {chemin}");
        let (st, r) = envoyer_avec(&ctx, &lecture, m, &chemin, Some(corps)).await;
        assert_eq!(
            (st, &r["error"]["code"]),
            (403, &json!("API_KEY_READ_ONLY")),
            "clé de lecture, {m} {chemin}"
        );
    }

    // Le même cycle par un comptable, puis par la clé d'écriture.
    for (jeton, nom) in [(&comptable, "Comptable"), (&ecriture, "Clé")] {
        let faire = async |m: &str, chemin: String, corps: Value, attendu: u16| -> Value {
            let (st, r) = envoyer_avec(&ctx, jeton, m, &chemin, Some(corps)).await;
            assert_eq!(st, attendu, "{nom}, {m} {chemin} : {r}");
            r
        };
        let v = |n: i64| json!({ "version": n });
        let b = faire("POST", "/buildings".into(), json!({ "name": nom }), 201).await["id"].clone();
        let u = faire(
            "POST",
            format!("/buildings/{b}/units"),
            json!({ "label": "A" }),
            201,
        )
        .await["id"]
            .clone();
        let cu = format!("/building-units/{u}");
        let cb = format!("/buildings/{b}");
        faire(
            "PUT",
            cu.clone(),
            json!({ "label": "B", "version": 1 }),
            200,
        )
        .await;
        faire("PUT", format!("{cu}/archive"), v(2), 200).await;
        faire("PUT", format!("{cu}/reactivate"), v(3), 200).await;
        faire("DELETE", cu, v(4), 204).await;
        faire(
            "PUT",
            cb.clone(),
            json!({ "name": format!("{nom} 2"), "version": 1 }),
            200,
        )
        .await;
        faire("PUT", format!("{cb}/archive"), v(2), 200).await;
        faire("PUT", format!("{cb}/reactivate"), v(3), 200).await;
        faire("DELETE", cb, v(4), 204).await;
    }
    let par_la_cle: i64 = sqlx::query_scalar(
        "SELECT COUNT(*) FROM audit_log WHERE entity_type LIKE 'building%' \
         AND actor_type = 'api_key' AND actor_api_key_id = ?",
    )
    .bind(cle_id)
    .fetch_one(&pool)
    .await
    .unwrap();
    assert_eq!(par_la_cle, 10, "les dix écritures de la clé portent la clé");
}

/// AC-8 — une autre société ne voit ni l'immeuble ni l'objet : `404` sur chaque
/// route qui les nomme, listes vides.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn isolation_par_societe(pool: MySqlPool) {
    let ctx = monter(&pool).await;
    let (b, u) = immeuble_et_objet(&ctx).await;
    let autre = sqlx::query(
        "INSERT INTO companies (name, address, org_type, accounting_language, instance_language) \
         VALUES ('Autre SA', 'Rue Autre 1, 1000 Lausanne', 'Pme', 'FR', 'FR')",
    )
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let admin = sqlx::query(
        "INSERT INTO users (username, password_hash, role, active, company_id) \
         VALUES ('admin-autre', ?, 'Admin', TRUE, ?)",
    )
    .bind(kesh_db::test_fixtures::ADMIN_PASSWORD_HASH)
    .bind(autre)
    .execute(&pool)
    .await
    .unwrap()
    .last_insert_id() as i64;
    let jwt = forge_jwt(admin, "Admin", autre);
    for chemin in ["/buildings?includeArchived=true", "/building-units"] {
        assert_eq!(
            envoyer_avec(&ctx, &jwt, "GET", chemin, None).await,
            (200, json!([])),
            "{chemin}"
        );
    }
    let fiche = ("GET", format!("/buildings/{b}"), Value::Null);
    let gestes = ecritures(b, u)
        .into_iter()
        .filter(|(_, chemin, _)| chemin != "/buildings");
    for (m, chemin, corps) in gestes.chain([fiche]) {
        let corps = (!corps.is_null()).then_some(corps);
        let (st, r) = envoyer_avec(&ctx, &jwt, m, &chemin, corps).await;
        assert_eq!(
            (st, &r["error"]["code"]),
            (404, &json!("NOT_FOUND")),
            "{m} {chemin}"
        );
    }
    let fiche = lire(&ctx, &format!("/buildings/{b}")).await;
    assert_eq!(fiche["units"][0]["label"], "Rez", "rien n'a changé");
}

/// Changer le libellé d'un objet pendant qu'une autre transaction efface son
/// immeuble : l'`UPDATE` tient l'objet et attend l'immeuble (la clé étrangère de
/// l'index unique réécrit), l'effacement tient l'immeuble et attend l'objet.
/// InnoDB annule la route, qui se rejoue et réussit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn modification_d_un_objet_rejouee_quand_elle_perd_l_interblocage(pool: MySqlPool) {
    let capture = CaptureRejeu::installer();
    let ctx = monter(&pool).await;
    let (b, u) = immeuble_et_objet(&ctx).await;
    let mut a = transaction_lourde(&pool).await;
    sqlx::query("SELECT id FROM buildings WHERE id = ? FOR UPDATE")
        .bind(b)
        .fetch_one(&mut *a)
        .await
        .unwrap();
    let chemin = format!("/building-units/{u}");
    let route = envoyer(
        &ctx,
        "PUT",
        &chemin,
        json!({ "label": "Rez gauche", "version": 1 }),
    );
    let effacement = async {
        attendre_une_requete_en_cours(&pool, &["UPDATE building_units"], || false).await;
        sqlx::query("SELECT COUNT(*) FROM building_units WHERE building_id = ? LOCK IN SHARE MODE")
            .bind(b)
            .fetch_one(&mut *a)
            .await
            .expect("la transaction lourde gagne le cycle");
        a.rollback().await.unwrap();
    };
    let ((st, r), ()) = tokio::join!(route, effacement);
    assert_eq!((st, &r["label"]), (200, &json!("Rez gauche")), "{r}");
    capture.exiger_un_rejeu("buildings::update_unit");
}

/// L'inverse : l'effacement de l'immeuble perd le cycle, se rejoue, et rend le
/// refus métier.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn effacement_d_un_immeuble_rejoue_quand_il_perd_l_interblocage(pool: MySqlPool) {
    let capture = CaptureRejeu::installer();
    let ctx = monter(&pool).await;
    let (b, _) = immeuble_et_objet(&ctx).await;
    let mut a = transaction_lourde(&pool).await;
    // Par l'index unique, celui que l'effacement lit (`COUNT(*)` ne prend pas la
    // ligne elle-même).
    sqlx::query("SELECT COUNT(*) FROM building_units WHERE building_id = ? FOR UPDATE")
        .bind(b)
        .fetch_one(&mut *a)
        .await
        .unwrap();
    let chemin = format!("/buildings/{b}");
    let route = envoyer(&ctx, "DELETE", &chemin, json!({ "version": 1 }));
    let modification = async {
        attendre_une_requete_en_cours(&pool, &["SELECT COUNT(*) FROM building_units"], || false)
            .await;
        sqlx::query("SELECT id FROM buildings WHERE id = ? LOCK IN SHARE MODE")
            .bind(b)
            .fetch_one(&mut *a)
            .await
            .expect("la transaction lourde gagne le cycle");
        a.rollback().await.unwrap();
    };
    let (reponse, ()) = tokio::join!(route, modification);
    refus(reponse, 409, "BUILDING_IN_USE", json!({ "unitCount": 1 }));
    capture.exiger_un_rejeu("buildings::delete");
}
