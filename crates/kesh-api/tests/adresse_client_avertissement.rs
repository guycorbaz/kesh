//! #173 — l'avertissement d'un `X-Forwarded-For` venu d'un émetteur non déclaré
//! paraît **une fois par démarrage**, par une route réelle.
//!
//! ⚠️ Un seul test dans ce binaire : le « une fois » vaut pour tout le processus.

mod common;

use axum::body::Body;
use axum::http::Request;
use common::capture_trace::CaptureTrace;
use common::mcp::{config, envoyer, routeur, static_dir};
use kesh_api::mcp::Registre;
use sqlx::MySqlPool;

/// Une connexion au corps valide, par le pair du routeur.
fn connexion(transmis: Option<&str>) -> Request<Body> {
    let mut demande = Request::builder()
        .method("POST")
        .uri("/api/v1/auth/login")
        .header("content-type", "application/json");
    if let Some(valeur) = transmis {
        demande = demande.header("x-forwarded-for", valeur);
    }
    demande
        .body(Body::from(r#"{"username":"inconnu","password":"faux"}"#))
        .unwrap()
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn dix_demandes_un_seul_avertissement(pool: MySqlPool) {
    const AVIS: &str = "KESH_TRUSTED_PROXIES";
    let capture = CaptureTrace::installer();
    let statique = static_dir();
    let mut declare = config();
    declare.trusted_proxies = vec!["172.18.0.0/16".parse().unwrap()];
    let app = |pair: &str| {
        routeur(
            pool.clone(),
            declare.clone(),
            statique.path(),
            Registre::standard(),
            pair,
        )
    };

    // Ni sans en-tête, ni depuis un proxy déclaré.
    envoyer(&app("192.0.2.9"), connexion(None)).await;
    envoyer(&app("172.18.0.1"), connexion(Some("203.0.113.7"))).await;
    capture.exiger("rate limit: failed attempt");
    capture.exiger_absent(AVIS);

    let non_declare = app("192.0.2.9");
    for n in 0..10 {
        envoyer(&non_declare, connexion(Some(&format!("203.0.113.{n}")))).await;
    }
    let avis: Vec<String> = capture
        .evenements()
        .into_iter()
        .filter(|e| e.contains(AVIS))
        .collect();
    assert_eq!(avis.len(), 1, "{avis:?}");
    assert!(avis[0].starts_with("WARN"), "{avis:?}");
    assert!(avis[0].contains("192.0.2.9"), "l'émetteur : {avis:?}");
    assert!(!avis[0].contains("203.0.113."), "valeur reçue : {avis:?}");
}
