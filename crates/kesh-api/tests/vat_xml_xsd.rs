//! Story 83-5b (AC-12) — les fichiers XML **produits par la route**, validés
//! contre le XSD eCH-0217 2.0.0, au gate local.
//!
//! Les XSD ne sont pas versionnés : ces tests sont ignorés par défaut et lisent
//! un répertoire local, par le validateur de la Story 83-5a
//! (`crates/kesh-vat/tests/xsd/validate.py`, lxml, réseau coupé — aucune copie
//! du script) :
//!
//! ```sh
//! KESH_ECH0217_DIR=<copie locale> cargo nextest run -E 'binary(vat_xml_xsd)' --run-ignored only
//! ```
//!
//! Lancés sans `KESH_ECH0217_DIR`, ou sans `python3` avec lxml, ils **échouent**
//! en le disant : un test qu'on lance ne passe jamais à vide.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use sqlx::MySqlPool;

use common::xml_tva::*;

const ENV: &str = "KESH_ECH0217_DIR";

fn repertoire_des_xsd() -> PathBuf {
    let d = std::env::var_os(ENV).unwrap_or_else(|| {
        panic!("{ENV} absent : donner le répertoire local des XSD eCH-0217 2.0.0")
    });
    let d = PathBuf::from(d);
    assert!(
        d.join("eCH-0217-2-0-0.xsd").is_file(),
        "{ENV} = {} : eCH-0217-2-0-0.xsd introuvable",
        d.display()
    );
    d
}

fn lxml_present() -> bool {
    Command::new("python3")
        .args(["-I", "-c", "import lxml.etree"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Écrit `xml` dans `CARGO_TARGET_TMPDIR`.
fn ecrire(nom: &str, xml: &str) -> PathBuf {
    let p = Path::new(env!("CARGO_TARGET_TMPDIR")).join(format!("vat-xml-{nom}.xml"));
    std::fs::write(&p, xml).unwrap();
    p
}

/// Valide les fichiers par le script de 83-5a ; rend (succès, sortie).
fn valider(fichiers: &[PathBuf]) -> (bool, String) {
    let dir = repertoire_des_xsd();
    assert!(
        lxml_present(),
        "aucun validateur XSD : installer python3 avec lxml"
    );
    let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("../kesh-vat/tests/xsd/validate.py");
    assert!(script.is_file(), "{} introuvable", script.display());
    let out = Command::new("python3")
        .arg("-I")
        .arg(script)
        .arg(&dir)
        .args(fichiers)
        .output()
        .unwrap();
    let texte = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), texte)
}

/// Chaque scénario de l'AC-11, produit par la route, est valide ; le nombre de
/// fichiers validés est asserté.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
#[ignore = "XSD eCH-0217 hors dépôt : KESH_ECH0217_DIR=<répertoire> --run-ignored only"]
async fn chaque_scenario_de_la_route_est_valide_contre_le_xsd(pool: MySqlPool) {
    repertoire_des_xsd();
    let (c, scenarios, _) = monter_les_scenarios(&pool).await;
    let mut fichiers = Vec::new();
    for s in &scenarios {
        let r = requete(&c, &s.chemin()).await;
        assert_eq!(r.status, 200, "{} : {}", s.nom, r.corps);
        fichiers.push(ecrire(s.nom, &r.corps));
    }
    let (ok, sortie) = valider(&fichiers);
    println!("{sortie}");
    assert!(ok, "validation XSD en échec :\n{sortie}");
    let valides = sortie
        .lines()
        .filter(|l| l.starts_with("valide : "))
        .count();
    assert_eq!(valides, scenarios.len(), "{sortie}");
    assert_eq!(valides, 11, "onze scénarios validés");
}

/// Sonde négative : un XML de la route altéré (un montant à trois décimales) est
/// refusé, et la sortie du validateur nomme l'élément.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
#[ignore = "XSD eCH-0217 hors dépôt : KESH_ECH0217_DIR=<répertoire> --run-ignored only"]
async fn le_validateur_n_est_pas_muet(pool: MySqlPool) {
    repertoire_des_xsd();
    let (c, _, _) = monter_les_scenarios(&pool).await;
    let r = requete(&c, &chemin_xml(2025, 1, "")).await;
    assert_eq!(r.status, 200, "{}", r.corps);
    let altere = r.corps.replace(
        "<eCH-0217:totalConsideration>2000.00<",
        "<eCH-0217:totalConsideration>2000.001<",
    );
    assert_ne!(altere, r.corps, "montage : l'altération a pris");
    let (ok, sortie) = valider(&[ecrire("altere", &altere)]);
    println!("{sortie}");
    assert!(!ok, "un XML invalide est passé :\n{sortie}");
    assert!(sortie.contains("totalConsideration"), "{sortie}");
}

/// Story 87-3a (AC-20, revue P1 M-2) — le XML d'une année en **contre-prestations
/// reçues** (méthode effective) produit par la route : `formOfReporting = 2`,
/// valide contre le XSD. Une facture différée de 2027, encaissée à moitié en T1
/// (le transfert compte au T1).
#[sqlx::test(migrations = "../kesh-db/test-schema")]
#[ignore = "XSD eCH-0217 hors dépôt : KESH_ECH0217_DIR=<répertoire> --run-ignored only"]
async fn une_annee_en_recu_est_valide_contre_le_xsd(pool: MySqlPool) {
    use common::tva::{code, compte, d, envoyer, inscrire};
    use kesh_core::accounting::vat_codes::VatMethod;
    use kesh_core::accounting::vat_settings::{VatConsideration, VatPeriodicity};
    use serde_json::json;

    repertoire_des_xsd();
    let c = common::tva::setup_a(&pool, Some(common::tva::instant("2027-06-30T10:00:00Z"))).await;
    let cid = c.seeded.company_id;
    inscrire(
        &pool,
        cid,
        d(2024, 1, 1),
        &[(
            2027,
            VatMethod::Effective,
            VatPeriodicity::Quarterly,
            VatConsideration::Received,
        )],
    )
    .await;
    sqlx::query(
        "UPDATE vat_years SET received_authorized_on = '2026-11-01' WHERE company_id = ? AND year = 2027",
    )
    .bind(cid)
    .execute(&pool)
    .await
    .unwrap();
    uid_valide(&pool, cid).await;
    let normal = code(&pool, cid, ("VN", "CH"), "sale", None, Some("normal")).await;
    compte(&pool, cid, "2201", "Liability", "VatPayableDeferred").await;
    sqlx::query("UPDATE company_invoice_settings SET default_vat_payable_account_id = ? WHERE company_id = ?")
        .bind(c.tva_due)
        .bind(cid)
        .execute(&pool)
        .await
        .unwrap();
    let client: i64 = sqlx::query_scalar(
        "INSERT INTO contacts (company_id, contact_type, name, is_client, is_supplier) \
         VALUES (?, 'Entreprise', 'Client fictif SA', TRUE, FALSE) RETURNING id",
    )
    .bind(cid)
    .fetch_one(&pool)
    .await
    .unwrap();
    let post = |chemin: String, corps: serde_json::Value| {
        let c = &c;
        async move { envoyer(c, reqwest::Method::POST, &chemin, corps).await }
    };
    let (s, b) = post(
        "/api/v1/invoices".into(),
        json!({ "contactId": client, "date": "2027-02-10", "lines": [{ "description": "Prestation",
            "quantity": "1", "unitPrice": "1000", "vatRate": "8.1", "vatCodeId": normal }] }),
    )
    .await;
    assert_eq!(s, 201, "{b}");
    let id = b["id"].as_i64().unwrap();
    let (s, v) = post(format!("/api/v1/invoices/{id}/validate"), json!({})).await;
    assert_eq!(s, 200, "{v}");
    let (s, r) = post(
        format!("/api/v1/invoices/{id}/settlements"),
        json!({ "settlementType": "internal_account", "accountId": c.seeded.accounts["1000"],
            "amount": "540.50", "settledOn": "2027-03-10", "version": v["version"] }),
    )
    .await;
    assert!(s == 200 || s == 201, "{r}");
    let x = requete(&c, &chemin_xml(2027, 1, "")).await;
    assert_eq!(x.status, 200, "{}", x.corps);
    assert_eq!(valeur(&x.corps, "formOfReporting").as_deref(), Some("2"));
    let (ok, sortie) = valider(&[ecrire("recu-2027-1", &x.corps)]);
    println!("{sortie}");
    assert!(ok, "validation XSD en échec :\n{sortie}");
    assert_eq!(
        sortie
            .lines()
            .filter(|l| l.starts_with("valide : "))
            .count(),
        1,
        "{sortie}"
    );
}

/// Story 86-5a1 (AC-22 a) — le fichier d'un semestre TDFN (méthode simple, deux
/// activités, une acquisition, une correction au 415), produit par la route, est
/// valide ; altéré (un `activityID` de quatre caractères), il est refusé.
#[sqlx::test(migrations = "../kesh-db/test-schema")]
#[ignore = "XSD eCH-0217 hors dépôt : KESH_ECH0217_DIR=<répertoire> --run-ignored only"]
async fn le_fichier_tdfn_de_la_route_est_valide_contre_le_xsd(pool: MySqlPool) {
    use common::tdfn::*;
    use common::tva::*;
    repertoire_des_xsd();
    let c = setup_a(&pool, Some(instant("2026-07-15T10:00:00Z"))).await;
    let cid = c.seeded.company_id;
    inscrire(&pool, cid, d(2020, 1, 1), &[tdfn_semestrielle(2026)]).await;
    uid_valide(&pool, cid).await;
    for (numero, taux, code, montant) in [
        ("10001", "6.2", "ACT1", "1000.00"),
        ("10002", "0.6", "ACT2", "2500.00"),
    ] {
        let a = activite(&c, numero, "Activité fictive").await;
        taux_net(&c, a, 2026, "net_tax_rate", taux).await;
        let x = code_d_activite(&c, code, a).await;
        vente_d_activite(&c, (2026, 3, 10), x, montant).await;
    }
    let acq = code(
        &pool,
        cid,
        ("ACQ", "CH"),
        "acquisition",
        None,
        Some("normal"),
    )
    .await;
    let corr = code(
        &pool,
        cid,
        ("COR", "CH"),
        "correction",
        Some(415),
        Some("normal"),
    )
    .await;
    let a = c.seeded.accounts.clone();
    poser_sql(
        &c,
        d(2026, 4, 2),
        &[
            (a["1100"], "0", "2120.00", None),
            (a["4000"], "2000.00", "0", Some((acq, "base", 1))),
            (a["4000"], "120.00", "0", Some((corr, "base", 2))),
        ],
    )
    .await;
    let r = requete(&c, &chemin_xml(2026, 1, "")).await;
    assert_eq!(r.status, 200, "{}", r.corps);
    assert!(r.corps.contains("simpleTaxRateMethod"), "{}", r.corps);
    let altere = r.corps.replace(">10001<", ">1001<");
    assert_ne!(altere, r.corps, "montage : l'altération a pris");
    let (ok, sortie) = valider(&[ecrire("tdfn", &r.corps)]);
    println!("{sortie}");
    assert!(ok, "validation XSD en échec :\n{sortie}");
    let (ok, sortie) = valider(&[ecrire("tdfn-altere", &altere)]);
    println!("{sortie}");
    assert!(!ok, "un XML invalide est passé :\n{sortie}");
}

/// Story 86-5a1 (passe ciblée P2, L2 b) — le fichier d'une période TDFN à cheval
/// sur deux années (une même activité à deux taux nets : deux
/// `suppliesPerTaxRate`), tiré du formulaire pur partagé
/// (`entree_tdfn_a_cheval_sur_deux_annees`) par la conversion et la crate, est
/// valide contre le XSD.
#[test]
#[ignore = "XSD eCH-0217 hors dépôt : KESH_ECH0217_DIR=<répertoire> --run-ignored only"]
fn le_fichier_tdfn_a_cheval_sur_deux_annees_est_valide_contre_le_xsd() {
    use kesh_api::services::vat_xml::{
        Entete, VERSION_DU_PRODUIT, reference_du_depot, vers_vat_return,
    };
    use kesh_core::accounting::vat_form::calculer_formulaire;
    use kesh_core::accounting::vat_form_generateur::entree_tdfn_a_cheval_sur_deux_annees;
    use kesh_vat::{Date, Options, Rounding, SubmissionType, Timestamp};
    repertoire_des_xsd();
    let f = calculer_formulaire(&entree_tdfn_a_cheval_sur_deux_annees());
    let e = Entete {
        uid: "CHE100000012".into(),
        organisation_name: "Société Fictive SA".into(),
        generation_time: Timestamp::from_unix_seconds(1_767_225_600).unwrap(),
        du: Date::new(2025, 7, 1).unwrap(),
        au: Date::new(2026, 6, 30).unwrap(),
        type_de_depot: SubmissionType::FirstFiling,
        business_reference_id: reference_du_depot(
            chrono::NaiveDate::from_ymd_opt(2025, 7, 1).unwrap(),
            chrono::NaiveDate::from_ymd_opt(2026, 6, 30).unwrap(),
            SubmissionType::FirstFiling,
        ),
        texte_280: String::new(),
        product_version: VERSION_DU_PRODUIT.to_string(),
    };
    let r = vers_vat_return(&f, &e).expect("conversion");
    let fichier = kesh_vat::generate(
        &r,
        &Options {
            rounding: Rounding::Cent,
            business_checks: true,
        },
    )
    .expect("fichier écrit");
    assert_eq!(
        fichier.xml.matches("activityID").count(),
        4,
        "deux lignes : {}",
        fichier.xml
    );
    let (ok, sortie) = valider(&[ecrire("tdfn-a-cheval", &fichier.xml)]);
    println!("{sortie}");
    assert!(ok, "validation XSD en échec :\n{sortie}");
}
