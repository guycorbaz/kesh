//! Story 86-5a1 — le formulaire, la concordance, le fichier XML et l'export
//! d'une période **TDFN**, par HTTP (AC-11, AC-15, AC-22 b à e, AC-23, AC-24,
//! AC-27). Montage `common::tdfn` (C-5a-24) : activités, codes d'activité et taux
//! nets par les routes de 86-1b, ventes d'activité posées par SQL direct en rôle
//! `base`, sans ligne de TVA. Fixtures fictives (numéros d'activité et taux
//! synthétiques, UID fictif valide).

mod common;

use rust_decimal_macros::dec;
use serde_json::Value;
use sqlx::MySqlPool;

use common::tdfn::*;
use common::tva::*;
use common::xml_tva::*;

/// L'instant des tests : le premier semestre 2026 est terminé.
const INSTANT: &str = "2026-07-15T10:00:00Z";

/// Une société inscrite dès 2020, années 2024 et 2026 en TDFN semestrielle ;
/// l'activité `10001` (6,2 % en 2024 et en 2026) et son code ; UID fictif.
async fn monter(pool: &MySqlPool) -> (Ctx, i64, i64) {
    let c = setup_a(pool, Some(instant(INSTANT))).await;
    let cid = c.seeded.company_id;
    inscrire(
        pool,
        cid,
        d(2020, 1, 1),
        &[tdfn_semestrielle(2024), tdfn_semestrielle(2026)],
    )
    .await;
    uid_valide(pool, cid).await;
    let a = activite(&c, "10001", "Conseil").await;
    taux_net(&c, a, 2024, "net_tax_rate", "6.2").await;
    taux_net(&c, a, 2026, "net_tax_rate", "6.2").await;
    let x = code_d_activite(&c, "ACT1", a).await;
    (c, a, x)
}

fn codes_des(v: &Value) -> Vec<String> {
    v.as_array()
        .unwrap()
        .iter()
        .map(|w| w["code"].as_str().unwrap().to_string())
        .collect()
}

/// AC-24 — le formulaire d'une année TDFN : `200`, la méthode, les chiffres
/// TDFN, la ligne par activité, les contributions d'activité ; les périodes de
/// l'année disponibles.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_formulaire_d_une_annee_tdfn_est_servi(pool: MySqlPool) {
    let (c, a, x) = monter(&pool).await;
    let lignes = vente_d_activite(&c, (2026, 3, 10), x, "1000.00").await;
    let (s, l) = get(&c, "/api/v1/vat-periods/2026").await;
    assert_eq!(s, 200, "{l}");
    for p in l["periods"].as_array().unwrap() {
        assert_eq!(p["available"], true, "{p}");
    }
    let (s, f) = get(&c, "/api/v1/vat-periods/2026/1/form").await;
    assert_eq!(s, 200, "{f}");
    assert_eq!(f["method"], "net_tax_rate");
    let chiffres: Vec<u64> = f["figures"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x["box"].as_u64().unwrap())
        .collect();
    assert_eq!(
        chiffres,
        [
            200, 205, 220, 221, 225, 230, 235, 280, 289, 299, 415, 500, 510, 900, 910
        ]
    );
    assert_eq!(f["suppliesPerRate"], serde_json::json!([]));
    let act = &f["suppliesPerActivity"][0];
    assert_eq!(act["box"], 323);
    assert_eq!(act["activityId"], a);
    assert_eq!(act["activityNumber"], "10001");
    assert_eq!(act["label"], "Conseil");
    assert_eq!(dec_de(&act["rate"]), dec!(6.2));
    assert_eq!(dec_de(&act["base"]), dec!(1000));
    assert_eq!(dec_de(&act["tax"]), dec!(62));
    assert_eq!(dec_de(&f["totals"]["taxDue"]), dec!(62));
    assert!(f["warnings"].as_array().unwrap().is_empty(), "{f}");
    let la_vente = f["lines"]
        .as_array()
        .unwrap()
        .iter()
        .find(|x| x["lineId"] == lignes[1])
        .unwrap();
    assert!(
        la_vente["contributions"]
            .as_array()
            .unwrap()
            .iter()
            .any(|c| c["box"] == 323 && c["activityId"] == a),
        "{la_vente}"
    );
}

/// AC-11, AC-22 (d) — une année TDFN d'avant 2025 : formulaire calculé, sans
/// avertissement neuf ; fichier refusé (`SIMPLE_METHOD_BEFORE_2025`).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_annee_tdfn_d_avant_2025(pool: MySqlPool) {
    let (c, _, x) = monter(&pool).await;
    vente_d_activite(&c, (2024, 3, 10), x, "1000.00").await;
    let (s, f) = get(&c, "/api/v1/vat-periods/2024/1/form").await;
    assert_eq!(s, 200, "{f}");
    assert!(f["warnings"].as_array().unwrap().is_empty(), "{f}");
    assert_eq!(dec_de(&f["suppliesPerActivity"][0]["tax"]), dec!(62));
    let r = requete(&c, &chemin_xml(2024, 1, "")).await;
    assert_eq!(r.status, 422, "{}", r.corps);
    let b = r.json();
    assert_eq!(code_erreur(&b), "VAT_XML_REJECTED");
    assert!(
        codes_des(&b["error"]["details"]["errors"])
            .contains(&"SIMPLE_METHOD_BEFORE_2025".to_string()),
        "{b}"
    );
}

/// AC-22 (b, c, e), AC-23 — le fichier XML d'un semestre TDFN : `200`, méthode
/// simple, sans TVA-0003 ; un code technique au taux de la norme passe ;
/// TVA-0005 ne refuse rien ; une trace `report.exported`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn le_fichier_xml_d_un_semestre_tdfn(pool: MySqlPool) {
    let (c, _, x) = monter(&pool).await;
    vente_d_activite(&c, (2026, 3, 10), x, "1000.00").await;
    let t = activite(&c, "T0005", "Prestations de 2024").await;
    taux_net(&c, t, 2026, "net_tax_rate", "3.00").await;
    let y = code_d_activite(&c, "ACT2", t).await;
    vente_d_activite(&c, (2026, 4, 2), y, "200.00").await;
    let avant = nombre_de_traces(&pool).await;
    let r = requete(&c, &chemin_xml(2026, 1, "")).await;
    assert_eq!(r.status, 200, "{}", r.corps);
    assert!(r.corps.contains("simpleTaxRateMethod"), "{}", r.corps);
    assert!(
        r.corps.contains(">10001<") && r.corps.contains(">T0005<"),
        "{}",
        r.corps
    );
    assert!(!r.corps.contains("opted"));
    assert!(!r.avertissements().contains(&"TVA-0003".to_string()));
    assert_eq!(r.compte_rendu()["payableTax"], "68.00");
    assert_eq!(nombre_de_traces(&pool).await, avant + 1);
    let (action, ..) = derniere_trace(&pool).await;
    assert_eq!(action, "report.exported");
}

/// AC-23 — une activité sans taux net de l'année : le formulaire est servi,
/// bloqué par `VAT_NET_RATE_MISSING` ; le fichier refusé `409
/// VAT_XML_FORM_NOT_FILEABLE`, avec le titre traduit.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_activite_sans_taux_bloque_le_fichier(pool: MySqlPool) {
    let (c, _, _) = monter(&pool).await;
    let sans = activite(&c, "10002", "Commerce").await;
    let y = code_d_activite(&c, "ACT3", sans).await;
    vente_d_activite(&c, (2026, 3, 10), y, "500.00").await;
    let (s, f) = get(&c, "/api/v1/vat-periods/2026/1/form").await;
    assert_eq!(s, 200, "{f}");
    let w = f["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["code"] == "VAT_NET_RATE_MISSING")
        .expect("avertissement du taux manquant");
    assert_eq!(w["blocking"], true);
    assert_eq!(w["activityId"], sans);
    assert!(f["suppliesPerActivity"][0]["rate"].is_null(), "{f}");
    let r = requete(&c, &chemin_xml(2026, 1, "")).await;
    assert_eq!(r.status, 409, "{}", r.corps);
    let b = r.json();
    assert_eq!(code_erreur(&b), "VAT_XML_FORM_NOT_FILEABLE");
    let refus = &b["error"]["details"]["warnings"][0];
    assert_eq!(refus["code"], "VAT_NET_RATE_MISSING");
    assert!(!refus["title"].as_str().unwrap().is_empty());
    assert!(!refus["title"].as_str().unwrap().starts_with("vat-form-"));
}

/// AC-15, AC-17 — la concordance d'une période TDFN : servie, équilibrée sans
/// ligne sur un compte de TVA ; le formulaire n'attend rien des comptes ; les
/// totaux calculés sont portés à part.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_concordance_d_une_periode_tdfn(pool: MySqlPool) {
    let (c, _, x) = monter(&pool).await;
    vente_d_activite(&c, (2026, 3, 10), x, "1000.00").await;
    let (s, b) = get(&c, "/api/v1/vat-periods/2026/1/concordance").await;
    assert_eq!(s, 200, "{b}");
    assert_eq!(b["method"], "net_tax_rate");
    assert_eq!(b["status"], "balanced", "{b}");
    assert_eq!(dec_de(&b["form"]["taxDue"]), dec!(0));
    assert_eq!(dec_de(&b["computedTotals"]["taxDue"]), dec!(62));
    assert_eq!(dec_de(&b["computedTotals"]["inputTax"]), dec!(0));
    // Une ligne sans code sur le compte de TVA due : un écart.
    poser_sql(
        &c,
        d(2026, 4, 1),
        &[
            (c.seeded.accounts["1100"], "10.00", "0", None),
            (c.tva_due, "0", "10.00", None),
        ],
    )
    .await;
    let (_, b) = get(&c, "/api/v1/vat-periods/2026/1/concordance").await;
    assert_eq!(
        b["discrepancies"][0]["kind"], "UNCODED_LINE_ON_VAT_ACCOUNT",
        "{b}"
    );
}

/// AC-27 — l'export PDF et CSV d'une période TDFN, sans garde : `200`, une trace
/// `report.exported` chacun (la mise en page TDFN est la 86-5b).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_export_d_une_periode_tdfn_est_servi(pool: MySqlPool) {
    let (c, _, x) = monter(&pool).await;
    vente_d_activite(&c, (2026, 3, 10), x, "1000.00").await;
    for format in ["pdf", "csv"] {
        let avant = nombre_de_traces(&pool).await;
        let r = requete(
            &c,
            &format!("/api/v1/vat-periods/2026/1/form/export?format={format}"),
        )
        .await;
        assert_eq!(r.status, 200, "{format} : {}", r.corps);
        assert_eq!(nombre_de_traces(&pool).await, avant + 1, "{format}");
        let (action, ..) = derniere_trace(&pool).await;
        assert_eq!(action, "report.exported");
    }
}
