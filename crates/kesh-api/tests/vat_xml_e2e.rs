//! Story 83-5b — le décompte de TVA au format XML eCH-0217 2.0.0, **par HTTP** :
//! `GET /api/v1/vat-periods/{year}/{period}/xml`.
//!
//! - AC-1 : l'ordre des contrôles (paramètres, type 3, année, refus du
//!   formulaire), aucun refus tracé ;
//! - AC-3 : le formulaire non déposable (`409`), le code étranger sans effet ;
//! - AC-4 : en-têtes, nom du fichier (provisoire, rectificatif), compte rendu ;
//! - AC-5 : les refus de la conversion et de la crate (`422`), tous réunis ;
//! - AC-8 : le 500 du grand livre contre celui du fichier, au même arrondi ;
//!   la diminution d'une vente ancienne au taux ancien (Q-1-8), l'exportation
//!   diminuée (Q-1-3) ;
//! - AC-10 : la trace (session, clé d'API), le rôle Consultation ;
//! - AC-11 : la forme du XML relu par `quick-xml`, scénario par scénario, le 500
//!   recalculé depuis le XML relu, l'élément 383 contre la ligne du PDF.
//!
//! Montage : `common::tva` et `common::xml_tva` (scénarios partagés avec
//! `vat_xml_xsd.rs`). Les codes se créent par genre, chiffre, catégorie et
//! juridiction — aucun nom du jeu suisse. Fixtures fictives.

mod common;

#[path = "common/source_assainie.rs"]
mod assainissement;

use std::collections::BTreeMap;
use std::str::FromStr;

use kesh_core::accounting::vat_form::LigneParTaux;
use kesh_db::entities::audit_log::Acteur;
use kesh_db::entities::{NewUser, Role};
use kesh_db::repositories::{journal_entries, users};
use rust_decimal::{Decimal, RoundingStrategy};
use rust_decimal_macros::dec;
use serde_json::{Value, json};
use sqlx::MySqlPool;

use common::tva::*;
use common::xml_tva::*;

// ---------------------------------------------------------------------------
// Outils
// ---------------------------------------------------------------------------

/// Les éléments qui portent un montant.
const ELEMENTS_DE_MONTANT: [&str; 17] = [
    "totalConsideration",
    "suppliesToForeignCountries",
    "suppliesAbroad",
    "transferNotificationProcedure",
    "suppliesExemptFromTax",
    "reductionOfConsideration",
    "amountVariousDeduction",
    "opted",
    "turnover",
    "inputTaxMaterialAndServices",
    "inputTaxInvestments",
    "subsequentInputTaxDeduction",
    "inputTaxCorrections",
    "inputTaxReductions",
    "payableTax",
    "subsidies",
    "donations",
];

/// Les éléments facultatifs : absents quand ils seraient nuls (C-5b-10).
const ELEMENTS_FACULTATIFS: [&str; 14] = [
    "suppliesToForeignCountries",
    "suppliesAbroad",
    "transferNotificationProcedure",
    "suppliesExemptFromTax",
    "reductionOfConsideration",
    "amountVariousDeduction",
    "opted",
    "inputTaxMaterialAndServices",
    "inputTaxInvestments",
    "subsequentInputTaxDeduction",
    "inputTaxCorrections",
    "inputTaxReductions",
    "subsidies",
    "donations",
];

fn dec_xml(s: &str) -> Decimal {
    Decimal::from_str(s).unwrap_or_else(|_| panic!("montant illisible : {s}"))
}

/// Le 500/510 recalculé depuis le XML relu, par les formules de la norme
/// (§ 6.2.3 : `+ 3xx + 38x − 400 − 405 − 410 + 415 + 420`), sans le code de
/// calcul de la crate, puis arrondi : au centime (demi loin de zéro) ou aux
/// 5 centimes inférieurs.
fn cinq_cent_recalcule(xml: &str, cinq_centimes: bool) -> Decimal {
    let mut impot = Decimal::ZERO;
    for parent in ["suppliesPerTaxRate", "acquisitionTax"] {
        for (taux, base) in lignes_de_taux(xml, parent) {
            impot += dec_xml(&base) * dec_xml(&taux) / dec!(100);
        }
    }
    let lu = |nom: &str| valeur(xml, nom).map_or(Decimal::ZERO, |v| dec_xml(&v));
    impot = impot
        - lu("inputTaxMaterialAndServices")
        - lu("inputTaxInvestments")
        - lu("subsequentInputTaxDeduction")
        + lu("inputTaxCorrections")
        + lu("inputTaxReductions");
    if cinq_centimes {
        (impot * dec!(20)).floor() / dec!(20)
    } else {
        impot.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero)
    }
}

async fn nom_de_la_societe(c: &Ctx) -> String {
    sqlx::query_scalar("SELECT name FROM companies WHERE id = ?")
        .bind(c.seeded.company_id)
        .fetch_one(&c.pool)
        .await
        .unwrap()
}

/// Le formulaire JSON d'une période (`200` exigé).
async fn formulaire(c: &Ctx, year: i32, period: u32) -> Value {
    let (s, f) = get(c, &format!("/api/v1/vat-periods/{year}/{period}/form")).await;
    assert_eq!(s, 200, "{f}");
    f
}

/// Les lignes d'acquisition du formulaire, en `LigneParTaux`.
fn acquisitions_du_formulaire(f: &Value) -> Vec<LigneParTaux> {
    f["acquisitions"]
        .as_array()
        .unwrap()
        .iter()
        .map(|l| LigneParTaux {
            chiffre: l["box"].as_u64().unwrap() as u16,
            category: l["category"].as_str().unwrap().into(),
            rate: dec_de(&l["rate"]),
            base: dec_de(&l["base"]),
            tax: dec_de(&l["tax"]),
        })
        .collect()
}

/// Les contrôles de forme communs à tout fichier rendu (AC-4, AC-11).
async fn controles_communs(c: &Ctx, s: &Scenario, r: &Reponse) {
    let nom = s.nom;
    assert_eq!(r.status, 200, "{nom} : {}", r.corps);
    assert_eq!(
        r.headers["content-type"], "application/xml; charset=utf-8",
        "{nom}"
    );
    assert!(
        r.corps
            .starts_with("<?xml version=\"1.0\" encoding=\"UTF-8\"?>"),
        "{nom} : déclaration UTF-8, sans BOM"
    );
    assert!(
        r.corps
            .contains(&format!("=\"{}\"", kesh_vat::xml::NAMESPACE)),
        "{nom}"
    );
    assert_eq!(nombre(&r.corps, "VATDeclaration"), 1, "{nom} : racine");
    let f = formulaire(c, s.year, s.period).await;
    assert_eq!(
        valeur(&r.corps, "uid").as_deref(),
        Some(UID_FICTIF),
        "{nom}"
    );
    assert_eq!(
        valeur(&r.corps, "organisationName"),
        Some(nom_de_la_societe(c).await),
        "{nom}"
    );
    assert_eq!(
        valeur(&r.corps, "reportingPeriodFrom").as_deref(),
        f["period"]["from"].as_str(),
        "{nom} : bornes assujetties"
    );
    assert_eq!(
        valeur(&r.corps, "reportingPeriodTill").as_deref(),
        f["period"]["till"].as_str(),
        "{nom}"
    );
    let rectificatif = s.params.contains("submissionType=2");
    assert_eq!(
        valeur(&r.corps, "typeOfSubmission").as_deref(),
        Some(if rectificatif { "2" } else { "1" }),
        "{nom}"
    );
    assert_eq!(
        valeur(&r.corps, "formOfReporting").as_deref(),
        Some("1"),
        "{nom}"
    );
    assert_eq!(
        valeur(&r.corps, "generationTime").as_deref(),
        Some(HORODATAGE_DES_SCENARIOS),
        "{nom} : instant de l'horloge arrêtée"
    );
    assert_eq!(
        valeur(&r.corps, "productVersion").as_deref(),
        Some(env!("CARGO_PKG_VERSION")),
        "{nom}"
    );
    assert!(
        nombre(&r.corps, "acquisitionTax") <= 1,
        "{nom} : une ligne 383 au plus"
    );
    for (n, v) in feuilles(&r.corps) {
        if ELEMENTS_DE_MONTANT.contains(&n.as_str()) {
            let (_, dec) = v
                .split_once('.')
                .unwrap_or_else(|| panic!("{nom} : {n} = {v}"));
            assert_eq!(dec.len(), 2, "{nom} : {n} = {v}, deux décimales");
        }
        if ELEMENTS_FACULTATIFS.contains(&n.as_str()) {
            assert_ne!(v, "0.00", "{nom} : {n} nul écrit");
        }
    }
    // Le compte rendu, et le 500 recalculé depuis le XML relu.
    let cr = r.compte_rendu();
    let cinq = s.params.contains("fiveCents") || f["roundPayableTo5ct"] == json!(true);
    let ecrit = valeur(&r.corps, "payableTax").expect("payableTax");
    assert_eq!(cr["payableTax"], json!(ecrit), "{nom}");
    assert_eq!(
        cinq_cent_recalcule(&r.corps, cinq),
        dec_xml(&ecrit),
        "{nom} : 500 recalculé depuis le XML relu"
    );
    assert_eq!(
        cr["rounding"],
        json!(if cinq { "fiveCents" } else { "cent" }),
        "{nom}"
    );
    let notices = cr["notices"].as_array().unwrap();
    assert_eq!(notices.len(), 1, "{nom}");
    assert_eq!(notices[0]["code"], "PORTAL_500_510_FALSE_DIFFERENCE");
    assert!(!notices[0]["message"].as_str().unwrap().is_empty());
    let nom_fichier = r.nom_du_fichier();
    assert!(nom_fichier.ends_with(".xml"), "{nom} : {nom_fichier}");
    assert!(
        nom_fichier.contains(&format!(
            "{}_{}",
            f["period"]["from"].as_str().unwrap(),
            f["period"]["till"].as_str().unwrap()
        )),
        "{nom} : bornes du fichier dans le nom ({nom_fichier})"
    );
}

// ---------------------------------------------------------------------------
// AC-11 — les scénarios, par la route
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_scenarios_par_la_route(pool: MySqlPool) {
    let (c, scenarios, _) = monter_les_scenarios(&pool).await;
    assert_eq!(scenarios.len(), 11, "montage : onze scénarios");
    for s in &scenarios {
        let r = requete(&c, &s.chemin()).await;
        controles_communs(&c, s, &r).await;
        let x = &r.corps;
        let w = r.avertissements();
        let cr = r.compte_rendu();
        let taux = |p| lignes_de_taux(x, p);
        match s.nom {
            "ventes-deux-taux-235-205-220-900" => {
                assert_eq!(valeur(x, "totalConsideration").as_deref(), Some("2000.00"));
                assert_eq!(valeur(x, "opted").as_deref(), Some("200.00"));
                assert_eq!(
                    valeur(x, "suppliesToForeignCountries").as_deref(),
                    Some("300.00")
                );
                assert_eq!(
                    valeur(x, "reductionOfConsideration").as_deref(),
                    Some("100.00")
                );
                assert_eq!(valeur(x, "subsidies").as_deref(), Some("400.00"));
                assert_eq!(
                    taux("suppliesPerTaxRate"),
                    vec![
                        ("8.1".into(), "1100.00".into()),
                        ("2.6".into(), "500.00".into())
                    ]
                );
                assert!(w.is_empty(), "{w:?}");
            }
            "acquisitions-deux-taux-410-415" => {
                assert_eq!(nombre(x, "acquisitionTax"), 1);
                assert!(w.contains(&"PORTAL_383_MIXED_RATES".to_string()), "{w:?}");
                assert_eq!(
                    valeur(x, "subsequentInputTaxDeduction").as_deref(),
                    Some("5.00")
                );
                assert_eq!(valeur(x, "inputTaxCorrections").as_deref(), Some("8.10"));
                // L'élément 383 contre la ligne du PDF (C-2-23) : la fonction de
                // `kesh-report`, appelée, non recalculée.
                let f = formulaire(&c, s.year, s.period).await;
                let fusion = kesh_report::acquisition_fusionnee(&acquisitions_du_formulaire(&f))
                    .expect("bases au centime : Some");
                assert_eq!(
                    taux("acquisitionTax"),
                    vec![(
                        fusion.line.tax_rate.to_string(),
                        fusion.line.turnover.to_string()
                    )]
                );
                assert_eq!(
                    fusion.line.tax_rate.to_string(),
                    "8.1",
                    "taux le plus élevé"
                );
                assert_ne!(
                    dec_xml(&fusion.line.turnover.to_string()),
                    dec_de(&f["totals"]["acquisitionBase"]),
                    "à plusieurs taux, la base n'est pas la somme des bases"
                );
            }
            "avoir-510-au-centime" => {
                assert_eq!(valeur(x, "payableTax").as_deref(), Some("-72.92"));
                assert!(w.is_empty(), "{w:?}");
            }
            "avoir-510-cinq-centimes" => {
                assert_eq!(valeur(x, "payableTax").as_deref(), Some("-72.95"));
                assert_eq!(cr["ledgerPayable"], "-72.95");
            }
            "periode-sans-ecriture" => {
                assert_eq!(valeur(x, "totalConsideration").as_deref(), Some("0.00"));
                assert_eq!(nombre(x, "suppliesPerTaxRate"), 0);
                assert_eq!(valeur(x, "payableTax").as_deref(), Some("0.00"));
            }
            "base-d-un-taux-negative" => {
                assert_eq!(
                    taux("suppliesPerTaxRate"),
                    vec![
                        ("8.1".into(), "1000.00".into()),
                        ("2.6".into(), "-200.00".into())
                    ]
                );
            }
            "cinq-centimes-par-le-parametre" => {
                assert_eq!(valeur(x, "payableTax").as_deref(), Some("8.15"));
                assert!(w.is_empty(), "même arrondi des deux côtés : {w:?}");
            }
            "exportation-negative" => {
                assert_eq!(
                    valeur(x, "suppliesToForeignCountries").as_deref(),
                    Some("-100.00")
                );
                assert_eq!(valeur(x, "totalConsideration").as_deref(), Some("-100.00"));
                assert_eq!(valeur(x, "reductionOfConsideration"), None, "jamais le 235");
            }
            "rectificatif" => {
                assert!(r.nom_du_fichier().ends_with("-rectificatif.xml"));
                assert!(valeur(x, "businessReferenceId").unwrap().ends_with("-2"));
                assert_eq!(cr["submissionType"], 2);
            }
            "inscription-en-cours-et-cinq-centimes-de-l-annee" => {
                assert_eq!(
                    valeur(x, "reportingPeriodFrom").as_deref(),
                    Some("2023-02-15")
                );
                assert!(w.contains(&"TVA-0003".to_string()), "{w:?}");
                assert_eq!(valeur(x, "payableTax").as_deref(), Some("7.75"));
                assert!(r.nom_du_fichier().contains("2023-02-15_2023-03-31"));
            }
            "periode-provisoire" => {
                assert!(
                    w.contains(&"VAT_XML_PERIOD_PROVISIONAL".to_string()),
                    "{w:?}"
                );
                assert!(r.nom_du_fichier().ends_with("-provisoire.xml"));
            }
            autre => panic!("scénario sans contrôle propre : {autre}"),
        }
    }
}

/// AC-11 — à **un seul taux**, l'élément 383 est la ligne de ce taux : base =
/// somme des bases, égale à `acquisitionBase`.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_element_383_a_un_seul_taux(pool: MySqlPool) {
    let (c, _, k) = monter_les_scenarios(&pool).await;
    saisir(
        &c,
        acquisition(&c, "2025-11-02", k.acquisition_normale, "8.10"),
    )
    .await;
    saisir(
        &c,
        acquisition(&c, "2025-11-03", k.acquisition_normale, "8.10"),
    )
    .await;
    let r = requete(&c, &chemin_xml(2025, 4, "")).await;
    assert_eq!(r.status, 200, "{}", r.corps);
    let f = formulaire(&c, 2025, 4).await;
    let fusion = kesh_report::acquisition_fusionnee(&acquisitions_du_formulaire(&f)).unwrap();
    assert_eq!(
        lignes_de_taux(&r.corps, "acquisitionTax"),
        vec![("8.1".to_string(), "200.00".to_string())]
    );
    assert_eq!(fusion.line.turnover.to_string(), "200.00");
    assert_eq!(dec_de(&f["totals"]["acquisitionBase"]), dec!(200));
    assert!(
        !r.avertissements()
            .contains(&"PORTAL_383_MIXED_RATES".to_string())
    );
}

/// AC-11 — un code `DE` de fixture ne change pas un octet du XML (l'horloge est
/// arrêtée : `generationTime` est le même).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_code_etranger_ne_change_pas_un_octet(pool: MySqlPool) {
    let (c, _, _) = monter_les_scenarios(&pool).await;
    let avant = requete(&c, &chemin_xml(2025, 1, "")).await;
    assert_eq!(avant.status, 200);
    saisir_une_vente_etrangere(&c, "2025-02-20").await;
    let apres = requete(&c, &chemin_xml(2025, 1, "")).await;
    assert_eq!(apres.status, 200, "{}", apres.corps);
    assert_eq!(avant.corps, apres.corps, "le code DE change le XML");
    assert!(apres.avertissements().is_empty());
}

// ---------------------------------------------------------------------------
// AC-1 — l'ordre des contrôles, aucun refus tracé
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_ordre_des_controles(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    uid_valide(&pool, cid).await;
    let traces = nombre_de_traces(&pool).await;
    for (chemin, statut, code_attendu, champ) in [
        // Les paramètres d'abord (année non réglée, année illisible).
        (
            "/api/v1/vat-periods/2019/1/xml?submissionType=3",
            409,
            "VAT_XML_SUBMISSION_TYPE_NOT_SERVED",
            "",
        ),
        (
            "/api/v1/vat-periods/abc/1/xml?submissionType=3",
            409,
            "VAT_XML_SUBMISSION_TYPE_NOT_SERVED",
            "",
        ),
        (
            "/api/v1/vat-periods/abc/1/xml?submissionType=x",
            400,
            "VALIDATION_ERROR",
            "submissionType",
        ),
        (
            "/api/v1/vat-periods/2025/1/xml?submissionType=x",
            400,
            "VALIDATION_ERROR",
            "submissionType",
        ),
        (
            "/api/v1/vat-periods/2025/1/xml?rounding=5ct",
            400,
            "VALIDATION_ERROR",
            "rounding",
        ),
        // Un paramètre répété : refus dans le corps de l'API, non en texte brut (L4 de la P1).
        (
            "/api/v1/vat-periods/2025/1/xml?submissionType=1&submissionType=2",
            400,
            "VALIDATION_ERROR",
            "submissionType",
        ),
        (
            "/api/v1/vat-periods/2025/1/xml?rounding=cent&rounding=fiveCents",
            400,
            "VALIDATION_ERROR",
            "rounding",
        ),
        // Puis l'année, puis les refus du formulaire.
        (
            "/api/v1/vat-periods/abc/1/xml",
            400,
            "VALIDATION_ERROR",
            "year",
        ),
        (
            "/api/v1/vat-periods/2019/1/xml",
            409,
            "VAT_FORM_UNAVAILABLE",
            "",
        ),
        (
            "/api/v1/vat-periods/2025/9/xml",
            404,
            "VAT_PERIOD_NOT_FOUND",
            "",
        ),
    ] {
        let r = requete(&c, chemin).await;
        assert_eq!(r.status, statut, "{chemin} : {}", r.corps);
        let b = r.json();
        assert_eq!(code_erreur(&b), code_attendu, "{chemin} : {b}");
        if !champ.is_empty() {
            assert!(
                b["error"]["message"].as_str().unwrap().contains(champ),
                "{chemin} nomme {champ} : {b}"
            );
        }
        if code_attendu == "VAT_XML_SUBMISSION_TYPE_NOT_SERVED" {
            // Story 84-5 (AC-14.2) : le refus renvoie à la concordance annuelle de
            // l'année du chemin, quand elle se lit.
            let mut attendu = json!({ "submissionType": 3, "reason": "needs_filed_returns" });
            if chemin.contains("/2019/") {
                attendu["annualReconciliation"] =
                    json!("/api/v1/vat-returns/annual-reconciliation?year=2019");
            }
            assert_eq!(b["error"]["details"], attendu);
        }
        if code_attendu == "VAT_FORM_UNAVAILABLE" {
            assert_eq!(b["error"]["details"]["reason"], "year_not_set");
        }
    }
    assert_eq!(
        nombre_de_traces(&pool).await,
        traces,
        "aucun refus n'écrit de trace"
    );
}

// ---------------------------------------------------------------------------
// AC-3 — le formulaire non déposable ; le code étranger sans effet
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn un_formulaire_non_deposable(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2025, 5, 1), &[effective_trimestrielle(2025)]).await;
    uid_valide(&pool, cid).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let a = c.seeded.accounts.clone();
    saisir(&c, vente(&c, "2025-05-10", normal, "100.00", "8.10")).await;
    // Une ligne `tax` datée d'un jour non inscrit (posée par SQL).
    let lignes = poser_sql(
        &c,
        d(2025, 4, 10),
        &[
            (a["1100"], "108.10", "0", None),
            (a["3000"], "0", "100.00", Some((normal, "base", 1))),
            (c.tva_due, "0", "8.10", Some((normal, "tax", 1))),
        ],
    )
    .await;
    let traces = nombre_de_traces(&pool).await;
    let r = requete(&c, &chemin_xml(2025, 2, "")).await;
    assert_eq!(r.status, 409, "{}", r.corps);
    let b = r.json();
    assert_eq!(code_erreur(&b), "VAT_XML_FORM_NOT_FILEABLE");
    let w = b["error"]["details"]["warnings"].as_array().unwrap();
    let hors = w
        .iter()
        .find(|x| x["code"] == "VAT_FORM_LINE_OUTSIDE_REGISTRATION")
        .unwrap_or_else(|| panic!("{b}"));
    assert!(
        hors["lineId"] == json!(lignes[1]) || hors["lineId"] == json!(lignes[2]),
        "{b}"
    );
    assert!(hors["count"].as_u64().unwrap() >= 1);
    assert!(!hors["title"].as_str().unwrap().is_empty());
    assert!(!b["error"]["message"].as_str().unwrap().is_empty());
    assert_eq!(nombre_de_traces(&pool).await, traces, "aucune trace");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_ecriture_etrangere_a_cote_des_suisses(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    uid_valide(&pool, cid).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    saisir(&c, vente(&c, "2025-05-10", normal, "100.00", "8.10")).await;
    saisir_une_vente_etrangere(&c, "2025-05-11").await;
    let r = requete(&c, &chemin_xml(2025, 2, "")).await;
    assert_eq!(r.status, 200, "{}", r.corps);
    assert!(r.avertissements().is_empty(), "{:?}", r.avertissements());
    assert_eq!(r.compte_rendu()["formWarnings"], json!({}));
    assert_eq!(
        valeur(&r.corps, "totalConsideration").as_deref(),
        Some("100.00")
    );
}

// ---------------------------------------------------------------------------
// AC-5 — les refus de la conversion et de la crate, tous réunis
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn uid_faux_et_taux_non_publie_reunis(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    poser_uid(&pool, cid, UID_CONTROLE_FAUX).await;
    // Une catégorie de test à un taux que l'AFC ne publie pas.
    sqlx::query(
        "INSERT INTO vat_rates (company_id, category, label, rate, valid_from) \
         VALUES (?, 'essai', 'Taux fictif', 5.00, '2020-01-01')",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    let aq = code(
        &pool,
        cid,
        ("AQE", "CH"),
        "acquisition",
        Some(400),
        Some("essai"),
    )
    .await;
    saisir(&c, acquisition(&c, "2025-05-02", aq, "5.00")).await;
    let traces = nombre_de_traces(&pool).await;
    let r = requete(&c, &chemin_xml(2025, 2, "")).await;
    assert_eq!(r.status, 422, "{}", r.corps);
    let b = r.json();
    assert_eq!(code_erreur(&b), "VAT_XML_REJECTED");
    let errors = b["error"]["details"]["errors"].as_array().unwrap();
    let codes: Vec<&str> = errors.iter().map(|e| e["code"].as_str().unwrap()).collect();
    assert!(codes.contains(&"UID_CHECK_DIGIT"), "{b}");
    assert!(codes.contains(&"TVA-0007"), "{b}");
    for e in errors {
        let m = e["message"].as_str().unwrap();
        assert!(!m.is_empty() && !m.contains("vat-xml-finding"), "{e}");
    }
    let taux = errors.iter().find(|e| e["code"] == "TVA-0007").unwrap();
    assert_eq!(taux["params"]["rate"], "5");
    assert!(taux["message"].as_str().unwrap().contains('5'), "{taux}");
    assert_eq!(nombre_de_traces(&pool).await, traces, "aucune trace");
}

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_base_declaree_a_quatre_decimales(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    uid_valide(&pool, cid).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let a = c.seeded.accounts.clone();
    saisir(
        &c,
        ecriture(
            "2025-05-02",
            "vente à base déclarée",
            json!([
                { "accountId": a["1100"], "debit": "8.10", "credit": "0" },
                tva_declaree(c.tva_due, normal, ("0", "8.10"), "100.0050"),
            ]),
        ),
    )
    .await;
    let traces = nombre_de_traces(&pool).await;
    let r = requete(&c, &chemin_xml(2025, 2, "")).await;
    assert_eq!(r.status, 422, "{}", r.corps);
    let b = r.json();
    let errors = b["error"]["details"]["errors"].as_array().unwrap();
    assert!(
        errors
            .iter()
            .all(|e| e["code"] == "KESH_AMOUNT_NOT_IN_CENTS"),
        "{b}"
    );
    let elements: Vec<&str> = errors
        .iter()
        .map(|e| e["params"]["element"].as_str().unwrap())
        .collect();
    assert!(elements.contains(&"totalConsideration"), "{elements:?}");
    assert!(
        elements.iter().any(|e| e.starts_with("suppliesPerTaxRate")),
        "{elements:?}"
    );
    assert_eq!(errors.len(), 2, "tous rendus : {b}");
    // Revue P1 (M2) : le chiffre ou le taux, dans les valeurs et dans le message rendu.
    let du_chiffre = errors
        .iter()
        .find(|e| e["params"]["element"] == "totalConsideration")
        .unwrap();
    assert_eq!(du_chiffre["params"]["box"], "200", "{b}");
    assert_eq!(du_chiffre["params"]["rate"], "none", "{b}");
    assert!(
        du_chiffre["message"].as_str().unwrap().contains("200"),
        "{b}"
    );
    let de_la_ligne = errors
        .iter()
        .find(|e| e["params"]["element"] == "suppliesPerTaxRate")
        .unwrap();
    assert_eq!(de_la_ligne["params"]["box"], "none", "{b}");
    assert!(
        de_la_ligne["message"]
            .as_str()
            .unwrap()
            // Le message écrit le taux dans la langue de l'instance (« 8,1 » en
            // français), `params` garde la forme machine (décision du mainteneur).
            .contains(
                &de_la_ligne["params"]["rate"]
                    .as_str()
                    .unwrap()
                    .replace('.', ",")
            ),
        "{b}"
    );
    assert_eq!(b["error"]["details"]["warnings"], json!([]));
    assert_eq!(nombre_de_traces(&pool).await, traces, "aucune trace");
}

// ---------------------------------------------------------------------------
// AC-8 — le 500 du grand livre contre celui du fichier
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn l_ecart_du_grand_livre_au_meme_arrondi(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    uid_valide(&pool, cid).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    // T1 : la TVA passée un centime au-dessus de base × taux ; T2 : juste.
    saisir(&c, vente(&c, "2025-02-03", normal, "100.00", "8.11")).await;
    saisir(&c, vente(&c, "2025-05-03", normal, "100.00", "8.10")).await;

    let r = requete(&c, &chemin_xml(2025, 1, "")).await;
    assert_eq!(r.status, 200, "{}", r.corps);
    let cr = r.compte_rendu();
    let ecart = cr["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .find(|w| w["code"] == "VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER")
        .unwrap_or_else(|| panic!("{cr}"))
        .clone();
    assert_eq!(ecart["params"]["ledger"], "8.11");
    assert_eq!(ecart["params"]["xml"], "8.10");
    assert_eq!(ecart["params"]["difference"], "-0.01");
    assert_eq!(cr["ledgerPayable"], "8.11");
    assert_eq!(cr["payableTax"], "8.10");

    let juste = requete(&c, &chemin_xml(2025, 2, "")).await;
    assert!(
        juste.avertissements().is_empty(),
        "{:?}",
        juste.avertissements()
    );

    // Même écart sous l'arrondi aux 5 centimes : les deux côtés au même arrondi
    // (8,11 → 8,10 ; 8,10 → 8,10), aucun écart.
    let cinq = requete(&c, &chemin_xml(2025, 1, "rounding=fiveCents")).await;
    assert_eq!(cinq.status, 200);
    assert!(
        cinq.avertissements().is_empty(),
        "{:?}",
        cinq.avertissements()
    );
    assert_eq!(cinq.compte_rendu()["ledgerPayable"], "8.10");
}

/// Q-1-8 (décision du décideur TVA) — la diminution en 2024 d'une vente de 2023
/// paraît au taux ancien et ne produit pas l'avertissement d'écart.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_diminution_d_une_vente_ancienne_au_taux_ancien(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    taux_2018_2023(&pool, cid).await;
    inscrire(
        &pool,
        cid,
        d(2020, 1, 1),
        &[effective_trimestrielle(2023), effective_trimestrielle(2024)],
    )
    .await;
    uid_valide(&pool, cid).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let vente_2023 = saisir(&c, vente(&c, "2023-11-10", normal, "100.00", "7.70")).await;
    journal_entries::reverse(
        &pool,
        cid,
        vente_2023,
        Acteur::utilisateur(c.seeded.admin_user_id),
        d(2024, 2, 10),
    )
    .await
    .expect("contre-passation");
    saisir(&c, vente(&c, "2024-02-12", normal, "500.00", "40.50")).await;
    let r = requete(&c, &chemin_xml(2024, 1, "")).await;
    assert_eq!(r.status, 200, "{}", r.corps);
    assert_eq!(
        lignes_de_taux(&r.corps, "suppliesPerTaxRate"),
        vec![
            ("8.1".to_string(), "500.00".to_string()),
            ("7.7".to_string(), "-100.00".to_string())
        ]
    );
    assert!(
        !r.avertissements()
            .contains(&"VAT_XML_PAYABLE_DIFFERS_FROM_LEDGER".to_string()),
        "{:?}",
        r.avertissements()
    );
}

/// Q-1-3 — une exportation diminuée réduit le 220 et le 200, jamais le 235.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn une_exportation_diminuee(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    uid_valide(&pool, cid).await;
    let export = code(&pool, cid, ("EXP", "CH"), "sale", Some(220), None).await;
    let a = c.seeded.accounts.clone();
    saisir(&c, vente_sans_tva(&c, "2025-05-02", export, "300.00")).await;
    saisir(
        &c,
        ecriture(
            "2025-05-03",
            "exportation diminuée",
            json!([
                { "accountId": a["3000"], "debit": "100.00", "credit": "0", "vat": vat(export, "base", 1) },
                { "accountId": a["1100"], "debit": "0", "credit": "100.00" },
            ]),
        ),
    )
    .await;
    let r = requete(&c, &chemin_xml(2025, 2, "")).await;
    assert_eq!(r.status, 200, "{}", r.corps);
    assert_eq!(
        valeur(&r.corps, "suppliesToForeignCountries").as_deref(),
        Some("200.00")
    );
    assert_eq!(
        valeur(&r.corps, "totalConsideration").as_deref(),
        Some("200.00")
    );
    assert_eq!(valeur(&r.corps, "reductionOfConsideration"), None);
}

// ---------------------------------------------------------------------------
// AC-10 — la trace et les exigences
// ---------------------------------------------------------------------------

#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn la_trace_et_les_exigences(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    uid_valide(&pool, cid).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    saisir(&c, vente(&c, "2025-05-02", normal, "1000.00", "81.00")).await;

    // Session : une trace, aux détails de C-5b-15 (bornes calendaires).
    let avant = nombre_de_traces(&pool).await;
    let r = requete(&c, &chemin_xml(2025, 2, "")).await;
    assert_eq!(r.status, 200, "{}", r.corps);
    assert_eq!(nombre_de_traces(&pool).await, avant + 1, "une trace");
    let (action, actor, cle, details) = derniere_trace(&pool).await;
    assert_eq!(
        (action.as_str(), actor.as_str(), cle),
        ("report.exported", "user", None)
    );
    assert_eq!(
        details,
        json!({
            "report_type": "vat-form", "format": "xml", "year": 2025, "period": 2,
            "period_start": "2025-04-01", "period_end": "2025-06-30",
            "submission_type": 1, "rounding": "cent", "payable_tax": "81.00",
        })
    );

    // Clé d'API : `actor_type = 'api_key'`.
    let (cle_id, jeton) =
        common::create_key_via_http(&c.client, &c.base_url, &c.admin, "lecture", "read").await;
    let r = requete_avec(
        &c,
        &jeton,
        &chemin_xml(2025, 2, "submissionType=2&rounding=fiveCents"),
    )
    .await;
    assert_eq!(r.status, 200, "{}", r.corps);
    let (action, actor, cle, details) = derniere_trace(&pool).await;
    assert_eq!(
        (action.as_str(), actor.as_str(), cle),
        ("report.exported", "api_key", Some(cle_id))
    );
    assert_eq!(details["submission_type"], 2);
    assert_eq!(details["rounding"], "fiveCents");

    // Le rôle Consultation est admis.
    let consultation = users::create(
        &pool,
        NewUser {
            username: "consultation".into(),
            password_hash: kesh_api::auth::password::hash_password("password123").unwrap(),
            role: Role::Consultation,
            active: true,
            company_id: cid,
            email: None,
        },
    )
    .await
    .unwrap()
    .id;
    let jwt = forge_jwt(consultation, "Consultation", cid);
    let r = requete_avec(&c, &jwt, &chemin_xml(2025, 2, "")).await;
    assert_eq!(r.status, 200, "Consultation : {}", r.corps);

    // Aucun refus n'écrit de trace (400, 409).
    let avant = nombre_de_traces(&pool).await;
    for chemin in [
        chemin_xml(2025, 2, "submissionType=x"),
        chemin_xml(2025, 2, "submissionType=3"),
        chemin_xml(2024, 2, ""),
    ] {
        let r = requete(&c, &chemin).await;
        assert!(r.status >= 400, "{chemin}");
    }
    assert_eq!(nombre_de_traces(&pool).await, avant);
}

/// Le compte rendu : `formWarnings` est un décompte par code des
/// avertissements non bloquants du formulaire.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn les_avertissements_du_formulaire_sont_decomptes(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    uid_valide(&pool, cid).await;
    let c415 = code(
        &pool,
        cid,
        ("C415", "CH"),
        "correction",
        Some(415),
        Some("normal"),
    )
    .await;
    let a = c.seeded.accounts.clone();
    // Une correction 415 au débit : chiffre négatif, avertissement non bloquant.
    saisir(
        &c,
        ecriture(
            "2025-05-11",
            "correction négative",
            json!([
                tva_declaree(c.impot_prealable, c415, ("8.10", "0"), "100.00"),
                { "accountId": a["4000"], "debit": "0", "credit": "8.10" },
            ]),
        ),
    )
    .await;
    let r = requete(&c, &chemin_xml(2025, 2, "")).await;
    assert_eq!(r.status, 200, "{}", r.corps);
    let fw: BTreeMap<String, Value> =
        serde_json::from_value(r.compte_rendu()["formWarnings"].clone()).unwrap();
    assert_eq!(
        fw.get("VAT_FORM_CORRECTION_NEGATIVE"),
        Some(&json!(1)),
        "{fw:?}"
    );
}

// ---------------------------------------------------------------------------
// AC-7 — garde de source (`source_assainie`)
// ---------------------------------------------------------------------------

/// Les fautes que la garde cherche dans un code assaini : contrôles métier
/// coupés, nom de code du jeu suisse écrit en dur, littéral de chiffre 3xx ou
/// 38x.
fn fautes_de_source(code: &str) -> Vec<String> {
    let mut fautes = Vec::new();
    if code.contains("business_checks: false") {
        fautes.push("business_checks: false".to_string());
    }
    for nom in ["\"TVA\"", "\"IPM\"", "\"IPI\"", "\"DIMCP\"", "\"EXPORT\""] {
        if code.contains(nom) {
            fautes.push(format!("nom de code {nom}"));
        }
    }
    // Un littéral numérique 3xx : ni lettre, chiffre, `_` ni `-` autour (le nom
    // d'un code de la crate, `portal-383-mixed-rates`, n'en est pas un).
    let chiffre = regex::Regex::new(r"(?:^|[^\w-])(3\d\d)(?:[^\w-]|$)").unwrap();
    for c in chiffre.captures_iter(code) {
        fautes.push(format!("chiffre {}", &c[1]));
    }
    fautes
}

#[test]
fn la_garde_de_source_du_service_xml() {
    let brut = std::fs::read_to_string(
        assainissement::racine_crates().join("kesh-api/src/services/vat_xml.rs"),
    )
    .unwrap();
    let code = assainissement::source_assainie(&brut);
    assert!(
        code.contains("pub fn vers_vat_return("),
        "montage : source lue"
    );
    assert!(
        code.contains("business_checks: true"),
        "montage : options lues"
    );
    assert_eq!(fautes_de_source(&code), Vec::<String>::new());
}

/// Témoin : la garde rougit sur un texte fautif, et ignore un bloc de test.
#[test]
fn la_garde_de_source_voit_un_texte_fautif() {
    let fautif = "fn f() { let o = Options { rounding, business_checks: false };\n\
                  let c = \"IPM\"; let n = 302; }\n\
                  #[cfg(test)]\nmod tests {\n    fn t() { let x = 383; }\n}\n";
    let fautes = fautes_de_source(&assainissement::source_assainie(fautif));
    assert_eq!(
        fautes,
        vec![
            "business_checks: false".to_string(),
            "nom de code \"IPM\"".to_string(),
            "chiffre 302".to_string()
        ]
    );
}

/// Story 85-8a1 (AC-6, M-C6) — une vente codée d'un code d'achat sur un compte
/// de produit : le formulaire porte `VAT_FORM_PURCHASE_CODE_ON_REVENUE`, **non
/// bloquant**, et le XML n'est pas refusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
async fn s8a1_un_code_d_achat_sur_un_produit_ne_bloque_pas_le_xml(pool: MySqlPool) {
    let c = setup(&pool).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[effective_trimestrielle(2025)]).await;
    uid_valide(&pool, cid).await;
    let normal = code(&pool, cid, ("V", "CH"), "sale", None, Some("normal")).await;
    let achat = code(&pool, cid, ("AF", "CH"), "purchase", None, None).await;
    saisir(&c, vente(&c, "2025-05-10", normal, "100.00", "8.10")).await;
    saisir(&c, vente_sans_tva(&c, "2025-05-11", achat, "40.00")).await;
    let f = formulaire(&c, 2025, 2).await;
    let w: Vec<&Value> = f["warnings"]
        .as_array()
        .unwrap()
        .iter()
        .filter(|x| x["code"] == "VAT_FORM_PURCHASE_CODE_ON_REVENUE")
        .collect();
    assert_eq!(w.len(), 1, "{f}");
    assert_eq!(w[0]["blocking"], false, "{f}");
    let r = requete(&c, &chemin_xml(2025, 2, "")).await;
    assert_eq!(r.status, 200, "XML non refusé : {}", r.corps);
}
