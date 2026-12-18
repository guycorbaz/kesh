//! Le montage commun des tests par HTTP qui lisent l'écriture de décompte d'un
//! décompte de TVA (Story tva4b-2) : une société assujettie en méthode
//! effective trimestrielle (2025), un code de vente et un code d'achat, un
//! compte de décompte (`VatSettlement`) ; dépôt, comptabilisation et annulation
//! par l'API (`POST /vat-returns`, `…/file`, `POST|DELETE …/settlement`).
//!
//! Employé par `vat_concordance_e2e.rs` (la concordance) et
//! `journal_entry_documents_e2e.rs` (les justificatifs). Les codes se créent
//! par genre, chiffre, catégorie et juridiction — aucun nom du jeu suisse.
//! Fixtures fictives.

use serde_json::{Value, json};
use sqlx::MySqlPool;

use super::tva::{Ctx, code, compte, d, effective_trimestrielle, envoyer, get, inscrire, saisir};
use super::xml_tva::achat;

/// L'année 2025 est terminée : ses périodes se déposent.
pub const INSTANT: &str = "2026-03-15T10:00:00Z";

/// Le montage d'un test.
pub struct Montage {
    pub c: Ctx,
    /// Code de vente au taux normal.
    pub normal: i64,
    /// Code d'achat (impôt préalable sur charges) au taux normal.
    pub achat: i64,
    /// Compte de décompte TVA (`VatSettlement`).
    pub decompte: i64,
}

/// Complète le contexte `c` : inscription et année 2025, identifiant valide,
/// codes, compte de décompte.
pub async fn monter_sur(pool: &MySqlPool, c: Ctx) -> Montage {
    let cid = c.seeded.company_id;
    inscrire(pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    super::xml_tva::uid_valide(pool, cid).await;
    let normal = code(pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let achat = code(
        pool,
        cid,
        ("ACH", "CH"),
        "purchase",
        Some(400),
        Some("normal"),
    )
    .await;
    let decompte = compte(pool, cid, "2201", "Liability", "VatSettlement").await;
    Montage {
        c,
        normal,
        achat,
        decompte,
    }
}

/// Une vente de 1000 + 81 et un achat de 200 + 16.20 aux dates données.
pub async fn vente_et_achat(m: &Montage, (vente, achat_le): (&str, &str)) {
    saisir(
        &m.c,
        super::tva::vente(&m.c, vente, m.normal, "1000.00", "81.00"),
    )
    .await;
    saisir(&m.c, achat(&m.c, achat_le, m.achat, "200.00", "16.20")).await;
}

/// Le décompte initial d'une période de 2025, créé puis déposé ; rend son
/// identifiant.
pub async fn deposer_initial(c: &Ctx, period: u32) -> i64 {
    let (s, b) = envoyer(
        c,
        reqwest::Method::POST,
        "/api/v1/vat-returns",
        json!({ "year": 2025, "period": period }),
    )
    .await;
    assert_eq!(s, 201, "création : {b}");
    let id = b["id"].as_i64().unwrap();
    let (s, b) = envoyer(
        c,
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": b["version"], "acknowledgeStale": true }),
    )
    .await;
    assert_eq!(s, 200, "dépôt : {b}");
    id
}

/// La version courante d'un décompte.
pub async fn version(c: &Ctx, id: i64) -> i64 {
    let (s, b) = get(c, &format!("/api/v1/vat-returns/{id}")).await;
    assert_eq!(s, 200, "{b}");
    b["version"].as_i64().unwrap()
}

/// Comptabilise le décompte `id` à la date `date` (`200` exigé) ; rend
/// l'identifiant de l'écriture de décompte.
pub async fn comptabiliser(c: &Ctx, id: i64, date: &str) -> i64 {
    let v = version(c, id).await;
    let (s, b) = envoyer(
        c,
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{id}/settlement"),
        json!({ "version": v, "date": date }),
    )
    .await;
    assert_eq!(s, 200, "comptabilisation : {b}");
    b["entry"]["id"].as_i64().unwrap()
}

/// Annule la comptabilisation du décompte `id` (`200` exigé) ; rend
/// l'identifiant de la contre-passation.
pub async fn annuler(c: &Ctx, id: i64) -> i64 {
    let v = version(c, id).await;
    let (s, b) = envoyer(
        c,
        reqwest::Method::DELETE,
        &format!("/api/v1/vat-returns/{id}/settlement"),
        json!({ "version": v }),
    )
    .await;
    assert_eq!(s, 200, "annulation : {b}");
    b["reversalEntry"]["id"].as_i64().unwrap()
}

/// Le décompte qu'une écriture de décompte porte, tel que la concordance le
/// rend (`settledVatReturn`), pour un initial trimestriel de 2025.
pub fn reference_initiale(id: i64, period: u32) -> Value {
    let (debut, fin) = match period {
        1 => ("2025-01-01", "2025-03-31"),
        2 => ("2025-04-01", "2025-06-30"),
        3 => ("2025-07-01", "2025-09-30"),
        _ => ("2025-10-01", "2025-12-31"),
    };
    json!({
        "vatReturnId": id, "year": 2025, "period": period, "periodicity": "quarterly",
        "kind": "initial", "revision": 1, "periodStart": debut, "periodEnd": fin
    })
}
