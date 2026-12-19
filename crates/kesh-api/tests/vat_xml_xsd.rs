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
