//! Story 83-6 (AC-1) — l'ancien rapport par taux n'est plus servi :
//! `GET /api/v1/reports/vat` et `GET /api/v1/reports/vat/export?format=pdf` ne
//! sont plus montées (changement de contrat de l'API, sans dépréciation).
//!
//! Deux montages, parce qu'une route absente ne répond pas pareil partout
//! (C-6-7) :
//!
//! - (a) dossier statique inexistant : la route absente rend `404` ;
//! - (b) dossier statique réel (l'image publiée sert l'application) : le repli
//!   du routeur rend `200` `text/html` et la page de l'application — un client
//!   de l'ancienne route doit lire le corps, non le seul code d'état.
//!
//! Sonde positive aux deux montages : `GET /api/v1/vat-periods/{year}` rend
//! `200` ou `409 VAT_FORM_UNAVAILABLE`, en `application/json` (le routeur est
//! monté, et la sonde ne se laisse pas tromper par le repli HTML).
//! Fixtures fictives.

mod common;

use std::net::SocketAddr;

use common::mcp::{INDEX_HTML, static_dir};
use common::tva::{Ctx, etat, setup};
use kesh_api::build_router;
use sqlx::MySqlPool;

/// Les deux routes retirées, avec des paramètres que l'ancien rapport lisait.
const RETIREES: [&str; 2] = [
    "/api/v1/reports/vat?fiscalYearId=1&periodStart=2025-01-01&periodEnd=2025-12-31",
    "/api/v1/reports/vat/export?format=pdf&fiscalYearId=1&periodStart=2025-01-01&periodEnd=2025-12-31",
];

/// La sonde positive : une route du décompte qui, elle, est montée.
const SONDE: &str = "/api/v1/vat-periods/2025";

/// Réponse brute : statut, type de contenu, corps.
struct Brute {
    statut: u16,
    type_contenu: String,
    corps: Vec<u8>,
}

async fn get_brut(c: &Ctx, base_url: &str, bearer: &str, chemin: &str) -> Brute {
    let resp = c
        .client
        .get(format!("{base_url}{chemin}"))
        .bearer_auth(bearer)
        .send()
        .await
        .unwrap();
    let statut = resp.status().as_u16();
    let type_contenu = resp
        .headers()
        .get(reqwest::header::CONTENT_TYPE)
        .map(|v| v.to_str().unwrap().to_string())
        .unwrap_or_default();
    let corps = resp.bytes().await.unwrap().to_vec();
    Brute {
        statut,
        type_contenu,
        corps,
    }
}

/// Un second serveur sur la même base, servant un dossier statique réel.
async fn servir_avec_statique(pool: &MySqlPool, statique: &std::path::Path) -> String {
    let app = build_router(etat(pool, None), statique.to_string_lossy().into_owned());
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
    format!("http://{addr}")
}

/// La sonde positive : `200` ou `409 VAT_FORM_UNAVAILABLE`, en JSON.
async fn sonde_positive(c: &Ctx, base_url: &str, bearer: &str, montage: &str) {
    let r = get_brut(c, base_url, bearer, SONDE).await;
    assert!(
        r.type_contenu.starts_with("application/json"),
        "{montage} : la sonde rend du JSON ({})",
        r.type_contenu
    );
    let corps: serde_json::Value = serde_json::from_slice(&r.corps).expect("JSON");
    match r.statut {
        200 => assert_eq!(corps["year"], 2025, "{montage} : {corps}"),
        409 => assert_eq!(
            corps["error"]["code"], "VAT_FORM_UNAVAILABLE",
            "{montage} : {corps}"
        ),
        s => panic!("{montage} : sonde en {s} : {corps}"),
    }
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_ancien_rapport_de_tva_n_est_plus_servi(pool: MySqlPool) {
    let c = setup(&pool).await;
    let (_, cle) =
        common::create_key_via_http(&c.client, &c.base_url, &c.admin, "lecture", "read").await;
    let porteurs = [("session", c.admin.as_str()), ("clé d'API", cle.as_str())];

    // (a) Sans dossier statique : 404.
    for (qui, bearer) in porteurs {
        for route in RETIREES {
            let r = get_brut(&c, &c.base_url, bearer, route).await;
            assert_eq!(r.statut, 404, "(a) {qui} {route}");
        }
        sonde_positive(&c, &c.base_url, bearer, &format!("(a) {qui}")).await;
    }

    // (b) Dossier statique réel : le repli rend la page de l'application.
    let statique = static_dir();
    let base_b = servir_avec_statique(&pool, statique.path()).await;
    for (qui, bearer) in porteurs {
        for route in RETIREES {
            let r = get_brut(&c, &base_b, bearer, route).await;
            assert_eq!(r.statut, 200, "(b) {qui} {route}");
            assert!(
                r.type_contenu.starts_with("text/html"),
                "(b) {qui} {route} : {}",
                r.type_contenu
            );
            assert_eq!(
                r.corps,
                INDEX_HTML.as_bytes(),
                "(b) {qui} {route} : le corps est la page de l'application"
            );
        }
        sonde_positive(&c, &base_b, bearer, &format!("(b) {qui}")).await;
    }
}
