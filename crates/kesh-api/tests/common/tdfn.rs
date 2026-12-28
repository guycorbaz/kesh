//! Le montage commun des tests par HTTP d'une année au taux de la dette fiscale
//! nette (TDFN) — Story 86-5a1 (C-5a-24), réemployable par 86-5a2, l'epic de
//! suite des taux forfaitaires (ex-86-6) et l'epic « Comptabiliser et payer »
//! (ex-86-7) : une année TDFN semestrielle, des activités et leurs codes créés
//! **par les routes** de 86-1b (jamais un code de vente imposable sans activité
//! posé par SQL, que l'API refuse en TDFN), les taux nets de l'année, et la pose
//! par SQL direct des ventes d'activité, TVA comprise, en rôle `base`, sans ligne
//! de TVA. Fixtures fictives (numéros d'activité et taux synthétiques).

use kesh_core::accounting::vat_codes::VatMethod;
use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use serde_json::json;

use super::tva::{Annee, Ctx, LigneSql, d, envoyer, poser_sql};

/// Le réglage d'une année en TDFN, semestrielle, contre-prestations convenues.
pub fn tdfn_semestrielle(year: i32) -> Annee {
    (
        year,
        VatMethod::NetTaxRate,
        VatPeriodicity::HalfYearly,
        VatConsideration::Agreed,
    )
}

/// Une activité créée par `POST /vat-activities` (86-1b) ; rend son identifiant.
pub async fn activite(c: &Ctx, numero: &str, libelle: &str) -> i64 {
    let (s, b) = envoyer(
        c,
        reqwest::Method::POST,
        "/api/v1/vat-activities",
        json!({ "activityNumber": numero, "label": libelle }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    b["activity"]["id"].as_i64().unwrap()
}

/// Un code d'activité (vente sans chiffre, catégorie `normal`, valide en TDFN
/// seule) créé par `POST /vat-codes` ; rend son identifiant.
pub async fn code_d_activite(c: &Ctx, code: &str, activite: i64) -> i64 {
    let (s, b) = envoyer(
        c,
        reqwest::Method::POST,
        "/api/v1/vat-codes",
        json!({ "code": code, "label": "Ventes de l'activité", "kind": "sale",
                "rateCategory": "normal", "methods": ["net_tax_rate"],
                "activityId": activite }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    b["id"].as_i64().unwrap()
}

/// Le taux net d'une activité pour une année (`PUT …/net-rates/{year}`).
pub async fn taux_net(c: &Ctx, activite: i64, annee: i32, methode: &str, taux: &str) {
    let (s, b) = envoyer(
        c,
        reqwest::Method::PUT,
        &format!("/api/v1/vat-activities/{activite}/net-rates/{annee}"),
        json!({ "method": methode, "rate": taux }),
    )
    .await;
    assert!(s == 200 || s == 201, "{s} {b}");
}

/// Une vente d'activité de `montant` TVA comprise, au crédit du compte de
/// produit `3000`, posée par SQL direct au jour `(annee, mois, jour)` : le code
/// en rôle `base`, aucune ligne de TVA. Rend les identifiants des lignes.
pub async fn vente_d_activite(
    c: &Ctx,
    (annee, mois, jour): (i32, u32, u32),
    code: i64,
    montant: &str,
) -> Vec<i64> {
    let a = &c.seeded.accounts;
    let lignes: [LigneSql<'_>; 2] = [
        (a["1100"], montant, "0", None),
        (a["3000"], "0", montant, Some((code, "base", 1))),
    ];
    poser_sql(c, d(annee, mois, jour), &lignes).await
}

/// Story 86-5a2 (C-5a-24) — le brouillon d'une période créé par `POST
/// /vat-returns` ; rend `(statut, corps)`.
pub async fn creer_brouillon(c: &Ctx, annee: i32, periode: u32) -> (u16, serde_json::Value) {
    envoyer(
        c,
        reqwest::Method::POST,
        "/api/v1/vat-returns",
        json!({ "year": annee, "period": periode }),
    )
    .await
}

/// Story 86-5a2 (C-5a-24) — le dépôt d'un brouillon (`POST …/file`, accusé du
/// brouillon périmé selon `accuse`) ; rend `(statut, corps)`.
pub async fn deposer_brouillon(
    c: &Ctx,
    id: i64,
    version: i64,
    accuse: bool,
) -> (u16, serde_json::Value) {
    envoyer(
        c,
        reqwest::Method::POST,
        &format!("/api/v1/vat-returns/{id}/file"),
        json!({ "version": version, "acknowledgeStale": accuse }),
    )
    .await
}

/// Story 86-5a2 (C-5a-24) — le décompte TDFN déposé d'une période : brouillon
/// créé puis déposé ; rend `(id, version)`.
pub async fn deposer_periode(c: &Ctx, annee: i32, periode: u32) -> (i64, i64) {
    let (s, b) = creer_brouillon(c, annee, periode).await;
    assert_eq!(s, 201, "création : {b}");
    let id = b["id"].as_i64().unwrap();
    let (s, b) = deposer_brouillon(c, id, b["version"].as_i64().unwrap(), true).await;
    assert_eq!(s, 200, "dépôt : {b}");
    (id, b["vatReturn"]["version"].as_i64().unwrap())
}
