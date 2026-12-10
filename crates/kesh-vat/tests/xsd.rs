//! Validation contre le XSD eCH-0217 2.0.0 et régénération de l'exemple officiel (fiche tva3-5a,
//! AC4, AC10).
//!
//! Les XSD et l'exemple officiel **ne sont pas versionnés** tant que leur licence n'est pas
//! tranchée (D7). Ces tests sont donc ignorés par défaut et lisent un répertoire local :
//!
//! ```sh
//! KESH_ECH0217_DIR=<copie locale des XSD et de l'exemple> cargo test -p kesh-vat -- --ignored
//! ```
//!
//! Lancés sans `KESH_ECH0217_DIR`, ou sans validateur (ni `xmllint`, ni `python3` avec lxml), ils
//! **échouent** : un test qu'on lance ne passe jamais à vide.

mod common;

use std::path::{Path, PathBuf};
use std::process::Command;

use common::*;
use kesh_vat::*;

/// L'exemple officiel de la norme (`eCH-0217_V2.0.0_example_effectiveReportingMethod.xml`) :
/// valeurs de remplissage, à régénérer sans contrôles métier.
fn official_example() -> VatReturn {
    let a = || "a".to_string();
    let v = chf("1.12");
    VatReturn {
        general: GeneralInformation {
            uid: Uid::parse("CHE123456789").unwrap(),
            organisation_name: a(),
            generation_time: Timestamp::parse("2001-12-17T09:30:47Z").unwrap(),
            reporting_period_from: Date::parse("1967-08-13").unwrap(),
            reporting_period_till: Date::parse("1967-08-13").unwrap(),
            type_of_submission: SubmissionType::FirstFiling,
            form_of_reporting: FormOfReporting::Agreed,
            business_reference_id: a(),
            sending_application: SendingApplication {
                manufacturer: a(),
                product: a(),
                product_version: a(),
            },
        },
        turnover: TurnoverComputation {
            total_consideration: v,
            supplies_to_foreign_countries: Some(v),
            supplies_abroad: Some(v),
            transfer_notification_procedure: Some(v),
            supplies_exempt_from_tax: Some(v),
            reduction_of_consideration: Some(v),
            various_deduction: Some(VariousDeduction {
                amount: v,
                description: "token".into(),
            }),
        },
        method: ReportingMethod::Effective(EffectiveMethod {
            gross_or_net: GrossOrNet::Net,
            opted: Some(v),
            supplies_per_tax_rate: vec![line("0", "1.12")],
            acquisition_tax: vec![line("0", "1.12")],
            input_tax_material_and_services: Some(v),
            input_tax_investments: Some(v),
            subsequent_input_tax_deduction: Some(v),
            input_tax_corrections: Some(v),
            input_tax_reductions: Some(v),
        }),
        payable_tax: Some(v),
        other_flows: OtherFlowsOfFunds {
            subsidies: Some(v),
            donations: Some(v),
        },
    }
}

/// Options de la régénération de l'exemple officiel.
fn example_options() -> Options {
    Options {
        rounding: Rounding::Cent,
        business_checks: false,
    }
}

const ENV: &str = "KESH_ECH0217_DIR";
const EXAMPLE: &str = "eCH-0217_V2.0.0_example_effectiveReportingMethod.xml";

fn ech_dir() -> PathBuf {
    let d = std::env::var_os(ENV).unwrap_or_else(|| {
        panic!(
            "{ENV} absent : donner le répertoire local des XSD eCH-0217 2.0.0 (fiche tva3-5a, D7)"
        )
    });
    let d = PathBuf::from(d);
    assert!(
        d.join("eCH-0217-2-0-0.xsd").is_file(),
        "{ENV} = {} : eCH-0217-2-0-0.xsd introuvable",
        d.display()
    );
    d
}

fn tmp() -> &'static Path {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
}

fn write_tmp(name: &str, xml: &str) -> PathBuf {
    let p = tmp().join(name);
    std::fs::write(&p, xml).unwrap();
    p
}

fn has_xmllint() -> bool {
    Command::new("xmllint")
        .arg("--version")
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

fn has_lxml() -> bool {
    Command::new("python3")
        .args(["-I", "-c", "import lxml.etree"])
        .output()
        .map(|o| o.status.success())
        .unwrap_or(false)
}

/// Valide des fichiers : `xmllint` (catalogue XML local de **tous** les XSD du répertoire,
/// `--nonet`) s'il est installé, sinon `python3 -I tests/xsd/validate.py` (lxml, réseau coupé).
/// Rend (succès, sortie). Échoue si aucun validateur n'est présent.
fn validate(files: &[PathBuf]) -> (bool, String) {
    let dir = ech_dir();
    let out = if has_xmllint() {
        let mut cat = String::from(
            "<?xml version=\"1.0\"?>\n<catalog xmlns=\"urn:oasis:names:tc:entity:xmlns:xml:catalog\">\n",
        );
        for e in std::fs::read_dir(&dir).unwrap() {
            let p = e.unwrap().path();
            let n = p.file_name().unwrap().to_string_lossy().to_string();
            if let Some(base) = n.strip_suffix(".xsd") {
                // eCH-0108-7-0 → http://www.ech.ch/xmlns/eCH-0108/7/eCH-0108-7-0.xsd
                let mut it = base.splitn(3, '-');
                let (a, b, rest) = (it.next().unwrap(), it.next().unwrap(), it.next().unwrap());
                let major = rest.split('-').next().unwrap();
                cat.push_str(&format!(
                    "  <uri name=\"http://www.ech.ch/xmlns/{a}-{b}/{major}/{n}\" uri=\"file://{}\"/>\n",
                    p.display().to_string().replace(' ', "%20")
                ));
            }
        }
        cat.push_str("</catalog>\n");
        // Un catalogue par processus de test : deux tests ne s'écrasent pas le même fichier.
        let c = write_tmp(
            &format!("catalogue-ech-{:?}.xml", std::thread::current().id()),
            &cat,
        );
        Command::new("xmllint")
            .env("XML_CATALOG_FILES", &c)
            .args(["--noout", "--nonet", "--schema"])
            .arg(dir.join("eCH-0217-2-0-0.xsd"))
            .args(files)
            .output()
            .unwrap()
    } else {
        assert!(
            has_lxml(),
            "aucun validateur XSD : installer xmllint, ou python3 avec lxml"
        );
        let script = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/xsd/validate.py");
        Command::new("python3")
            .arg("-I")
            .arg(script)
            .arg(&dir)
            .args(files)
            .output()
            .unwrap()
    };
    let text = format!(
        "{}{}",
        String::from_utf8_lossy(&out.stdout),
        String::from_utf8_lossy(&out.stderr)
    );
    (out.status.success(), text)
}

/// Tous les XML que produisent les cas synthétiques : quatre méthodes (effective nette, brute,
/// TDFN, forfait), trois types (1, 2, 3), un nom à échapper, une ligne 383 agrégée, et l'exemple.
fn produced() -> Vec<(String, String)> {
    let mut v: Vec<(String, String)> = valid_cases()
        .into_iter()
        .map(|(name, ret, _)| {
            (
                format!("{name}.xml"),
                generate(&ret, &Options::default()).unwrap().xml,
            )
        })
        .collect();
    let mut esc = effective_net_first_filing();
    esc.general.organisation_name = "Dupont & Fils <SA> \"l'Atelier\" – Zürich".into();
    v.push((
        "echappe.xml".into(),
        generate(&esc, &Options::default()).unwrap().xml,
    ));
    let mut mixed = simple_net_tax_rate();
    if let ReportingMethod::SimpleTaxRate(s) = &mut mixed.method {
        s.acquisition_tax = vec![line("8.1", "500"), line("2.6", "500")];
    }
    v.push((
        "tdfn-383-agregee.xml".into(),
        generate(&mixed, &Options::default()).unwrap().xml,
    ));
    v.push((
        "exemple-officiel.xml".into(),
        generate(&official_example(), &example_options())
            .unwrap()
            .xml,
    ));
    v
}

#[test]
#[ignore = "XSD eCH-0217 hors dépôt : KESH_ECH0217_DIR=<répertoire> cargo test -p kesh-vat -- --ignored"]
fn every_produced_xml_is_valid_against_the_xsd() {
    let produced = produced();
    assert_eq!(produced.len(), 8, "la matrice annoncée");
    let files: Vec<PathBuf> = produced.iter().map(|(n, x)| write_tmp(n, x)).collect();
    let (ok, out) = validate(&files);
    assert!(ok, "validation XSD en échec :\n{out}");
    // Le validateur nomme chaque fichier valide : aucun n'a été sauté.
    let valid = out
        .lines()
        .filter(|l| l.starts_with("valide : ") || l.ends_with(" validates"))
        .count();
    assert_eq!(valid, files.len(), "{out}");
    println!("{out}");
}

#[test]
#[ignore = "XSD eCH-0217 hors dépôt : KESH_ECH0217_DIR=<répertoire> cargo test -p kesh-vat -- --ignored"]
fn the_validator_is_not_silent() {
    // Sonde négative : un montant à trois décimales doit être refusé, et la sortie doit nommer
    // l'élément fautif (un import non résolu ne passe pas pour un refus).
    let xml = generate(&effective_net_first_filing(), &Options::default())
        .unwrap()
        .xml
        .replace(
            "<eCH-0217:totalConsideration>150000.00<",
            "<eCH-0217:totalConsideration>150000.001<",
        );
    assert!(xml.contains("150000.001"));
    let (ok, out) = validate(&[write_tmp("invalide.xml", &xml)]);
    assert!(!ok, "un XML invalide est passé :\n{out}");
    assert!(out.contains("totalConsideration"), "{out}");
    println!("{out}");
}

/// AC4 : l'exemple officiel régénéré à l'identique, à trois écarts près, documentés et seuls
/// admis : (1) le commentaire d'outil de la première ligne n'est pas reproduit ; (2) la
/// déclaration XML est écrite ; (3) fins de ligne LF, et une fin de ligne finale.
#[test]
#[ignore = "exemple eCH-0217 hors dépôt : KESH_ECH0217_DIR=<répertoire> cargo test -p kesh-vat -- --ignored"]
fn the_official_example_is_regenerated_identically() {
    let official = std::fs::read_to_string(ech_dir().join(EXAMPLE)).unwrap();
    let official = official.replace("\r\n", "\n");
    let (comment, official) = official.split_once('\n').unwrap();
    assert!(
        comment.starts_with("<!--") && comment.ends_with("-->"),
        "écart 1 : {comment}"
    );
    let produced = generate(&official_example(), &example_options())
        .unwrap()
        .xml;
    let (decl, produced) = produced.split_once('\n').unwrap();
    assert_eq!(decl, r#"<?xml version="1.0" encoding="UTF-8"?>"#, "écart 2");
    assert_eq!(
        produced.strip_suffix('\n'),
        Some(official),
        "écart non documenté avec l'exemple officiel"
    );
}
