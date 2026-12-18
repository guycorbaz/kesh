//! Validation du fichier `pain.001` produit contre le schéma XSD de SIX
//! (Story 101-1, #1843).
//!
//! Le XSD du dépôt (`docs/six-references/ig-credit-transfer-xml-schema-sps-2026-en/
//! pain.001.001.09.ch.03.xsd`) refuse tout `DbtrAgt/FinInstnId/Othr`. Ce test valide
//! le XML **réellement produit** par `generate_pain001` (et les deux fixtures) avec
//! `xmllint`. Il **échoue**, il ne saute pas, si `xmllint` est absent : sans lui la
//! validation serait muette (paquet `libxml2-utils`, `docs/ci.md`).
//!
//! Le schéma ne protège pas les valeurs (`Cd` et `MmbId` sont des textes libres) :
//! le test unitaire `dbtr_agt_porte_l_iid_de_l_iban` (`src/pain001/mod.rs`) les tient.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

use chrono::NaiveDate;
use kesh_payment::pain001::{
    CreditorAccount, Pain001Batch, Pain001Tx, PaymentReference, generate_pain001,
};
use rust_decimal_macros::dec;

fn xsd_path() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(
        "../../docs/six-references/ig-credit-transfer-xml-schema-sps-2026-en/pain.001.001.09.ch.03.xsd",
    )
}

/// Valide `xml` contre le XSD de SIX ; panique avec la sortie de `xmllint` sinon.
fn assert_valid(nom: &str, xml: &str) {
    let xsd = xsd_path();
    assert!(xsd.exists(), "XSD de SIX absent : {}", xsd.display());
    // Un répertoire propre à chaque appel (pid + compteur) : les tests tournent en
    // parallèle dans un même processus et ne suppriment que le leur.
    static COMPTEUR: AtomicUsize = AtomicUsize::new(0);
    let dir = std::env::temp_dir().join(format!(
        "kesh-pain001-xsd-{}-{}",
        std::process::id(),
        COMPTEUR.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&dir).expect("répertoire temporaire");
    let fichier = dir.join(format!("{nom}.xml"));
    std::fs::write(&fichier, xml).expect("écriture du XML");
    let sortie = Command::new("xmllint")
        .arg("--noout")
        .arg("--schema")
        .arg(&xsd)
        .arg(&fichier)
        .output()
        .expect("xmllint est requis pour ce test (paquet libxml2-utils) : il ne se saute pas");
    let _ = std::fs::remove_dir_all(&dir);
    assert!(
        sortie.status.success(),
        "{nom} ne valide pas contre le schéma SIX :\n{}",
        String::from_utf8_lossy(&sortie.stderr)
    );
}

fn tx_iban(n: u32, nom: &str, reference: &str) -> Pain001Tx {
    Pain001Tx {
        end_to_end_id: format!("PAY-00000001-{n:08}"),
        amount: dec!(1081.00),
        creditor_name: nom.into(),
        creditor_account: CreditorAccount::Iban("CH5604835012345678009".into()),
        reference: PaymentReference::Unstructured(reference.into()),
    }
}

fn tx_qr(n: u32) -> Pain001Tx {
    Pain001Tx {
        end_to_end_id: format!("PAY-00000001-{n:08}"),
        amount: dec!(540.50),
        creditor_name: "Fournisseur Beta".into(),
        creditor_account: CreditorAccount::QrIban("CH4431999123000889012".into()),
        reference: PaymentReference::Qrr("210000000003139471430009017".into()),
    }
}

fn lot(debtor_iban: &str, transactions: Vec<Pain001Tx>) -> Pain001Batch {
    Pain001Batch {
        msg_id: "MSG-XSD-0001".into(),
        payment_info_id: "PMT-XSD-0001".into(),
        creation_dt: NaiveDate::from_ymd_opt(2026, 12, 10)
            .unwrap()
            .and_hms_opt(9, 0, 0)
            .unwrap(),
        initiating_party: "Demo PME SA".into(),
        debtor_name: "Demo PME SA".into(),
        debtor_iban: debtor_iban.into(),
        requested_execution_date: NaiveDate::from_ymd_opt(2026, 12, 18).unwrap(),
        transactions,
    }
}

#[test]
fn lot_de_reference_valide_contre_le_schema_six() {
    let b = lot(
        "CH9300762011623852957",
        vec![
            tx_iban(1, "Fournisseur Alpha", "Facture A-2026-042"),
            tx_qr(2),
        ],
    );
    assert_valid("reference", &generate_pain001(&b).unwrap());
}

#[test]
fn lot_aux_caracteres_speciaux_valide_contre_le_schema_six() {
    let b = lot(
        "CH9300762011623852957",
        vec![tx_iban(
            1,
            "L'Atelier \"Été\" & Cie > Genève",
            "Facture n° 42 : <urgent> & \"payée\" d'avance, été 2026",
        )],
    );
    assert_valid("speciaux", &generate_pain001(&b).unwrap());
}

#[test]
fn debiteur_liechtensteinois_valide_contre_le_schema_six() {
    let b = lot(
        "LI21088100002324013AA",
        vec![tx_iban(1, "Fournisseur Alpha", "F 1")],
    );
    assert_valid("li", &generate_pain001(&b).unwrap());
}

#[test]
fn lot_d_une_seule_ligne_valide_contre_le_schema_six() {
    let b = lot("CH9300762011623852957", vec![tx_qr(1)]);
    assert_valid("une_ligne", &generate_pain001(&b).unwrap());
}

#[test]
fn les_deux_fixtures_valident_contre_le_schema_six() {
    for f in ["pain001_sample.xml", "pain001_special_chars.xml"] {
        let p = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("tests/fixtures")
            .join(f);
        let xml = std::fs::read_to_string(&p).expect("fixture lisible");
        assert_valid(f, &xml);
    }
}
