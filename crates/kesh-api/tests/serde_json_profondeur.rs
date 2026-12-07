//! #1949 (P1, RUSTSEC-2026-0650) — un message JSON forgé ne fait plus déborder la pile.
//!
//! Avant `serde_json` 1.0.157, une clé réservée faisait relire une chaîne comme un nouveau
//! document, et la limite de 128 niveaux repartait de zéro à chaque couche. `/mcp` lit son
//! corps en `serde_json::Value` (`mcp/transport.rs`) : le processus entier tombait.
//!
//! Ce binaire n'a que ce test : sur une version vulnérable, il ne rougit pas, il avorte
//! (`SIGABRT`), et emporterait ses voisins.

use kesh_api::mcp::MCP_CORPS_MAX;

/// Pile d'un thread de travail de tokio, celle où `/mcp` lit un corps.
const PILE_TOKIO: usize = 2 * 1024 * 1024;

/// `couches` documents emboîtés, chacun sous la limite de profondeur ordinaire.
fn emboiter(couches: usize) -> String {
    let mut texte = "1".to_string();
    for _ in 0..couches {
        let interieur = format!("{}{texte}{}", "[".repeat(120), "]".repeat(120))
            .replace('\\', "\\u005c")
            .replace('"', "\\u0022");
        texte = format!(r#"{{"$serde_json::private::RawValue":"{interieur}"}}"#);
    }
    texte
}

#[test]
fn un_corps_mcp_forge_ne_deborde_pas_la_pile() {
    let corps = emboiter(200);
    assert!(
        corps.len() <= MCP_CORPS_MAX,
        "le corps doit passer la borne de /mcp, sinon le test ne dit rien : {} octets",
        corps.len()
    );
    // Accepté ou refusé, peu importe : la lecture doit revenir.
    std::thread::Builder::new()
        .stack_size(PILE_TOKIO)
        .spawn(move || {
            drop(serde_json::from_slice::<serde_json::Value>(
                corps.as_bytes(),
            ))
        })
        .expect("thread")
        .join()
        .expect("la lecture revient");
}
