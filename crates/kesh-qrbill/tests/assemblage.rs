//! Story 80-5b (#223) — l'assemblage de plusieurs PDF en un : toutes les pages, dans
//! l'ordre, au contenu inchangé ; jamais un fichier auquel il manque une page. Données
//! inventées.

use kesh_qrbill::empreinte::{
    media_box, nombre_de_pages, polices, ressources, textes, textes_par_page,
};
use kesh_qrbill::fixtures::piece_de_test;
use kesh_qrbill::{
    Address, AddressType, Currency, InvoiceLinePdf, LinePdfKind, QrBillData, QrBillError,
    QrBillI18n, Reference, assembler, generate_qr_bill_pdf,
};
use printpdf::lopdf::{Dictionary, Document, Object};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

fn adresse(nom: &str) -> Address {
    Address {
        address_type: AddressType::Structured,
        name: nom.into(),
        line1: "Rue des Essais".into(),
        line2: "12".into(),
        postal_code: "1000".into(),
        town: "Lausanne".into(),
        country: "CH".into(),
    }
}

/// Le PDF de la facture `numero`, à `lignes` lignes de 100 francs, bulletin compris.
fn facture(numero: &str, lignes: usize) -> Vec<u8> {
    let total = dec!(100) * Decimal::from(lignes);
    let qr = QrBillData {
        creditor_iban: "CH9300762011623852957".into(),
        creditor: adresse("Bailleur Exemple"),
        ultimate_debtor: Some(adresse("Locataire Fictif")),
        amount: Some(total),
        currency: Currency::Chf,
        reference: Reference::None,
        unstructured_message: Some(format!("Facture {numero}")),
        billing_information: None,
    };
    let lignes = (1..=lignes)
        .map(|i| InvoiceLinePdf {
            kind: LinePdfKind::Priced,
            description: format!("Loyer {i} de {numero}"),
            quantity: dec!(1),
            unit_price: dec!(100),
            vat_rate: dec!(0),
            line_total: dec!(100),
        })
        .collect();
    let mut piece = piece_de_test(lignes);
    piece.invoice_number = numero.into();
    piece.creditor_name = "Bailleur Exemple".into();
    piece.debtor_name = "Locataire Fictif".into();
    generate_qr_bill_pdf(&qr, &piece, &QrBillI18n::default()).expect("rendu")
}

/// Le flux de contenu de chaque page, tel quel.
fn contenus(pdf: &[u8]) -> Vec<Vec<u8>> {
    let doc = Document::load_mem(pdf).unwrap();
    doc.page_iter()
        .map(|p| doc.get_page_content(p).unwrap())
        .collect()
}

/// Une description par page (« `n` … ») sans son numéro de page.
fn sans_numero(description: String) -> Vec<String> {
    description
        .lines()
        .map(|l| l.split_once(' ').expect("numéro de page").1.to_string())
        .collect()
}

fn refus(documents: &[Vec<u8>]) -> String {
    match assembler(documents) {
        Err(QrBillError::PdfGeneration(cause)) => cause,
        autre => panic!("{:?}", autre.map(|o| o.len())),
    }
}

/// M4 — trois factures, dans l'ordre donné.
#[test]
fn assemble_trois_documents_dans_l_ordre() {
    let numeros = ["F-2027-0002", "F-2027-0003", "F-2027-0001"];
    let documents = numeros.map(|n| facture(n, 1));
    let pages = textes_par_page(&assembler(&documents).unwrap());
    assert_eq!(pages.len(), 3);
    for (numero, page) in numeros.iter().zip(&pages) {
        for autre in numeros {
            assert_eq!(
                page.iter().any(|(_, _, t)| t.contains(autre)),
                autre == *numero,
                "page de {numero}, texte de {autre}"
            );
        }
    }
}

/// Le contenu de chaque page, à l'octet, ses polices, ses ressources et son format.
#[test]
fn contenu_de_chaque_page_inchange() {
    let documents = [facture("F-1", 2), facture("F-2", 40), facture("F-3", 1)];
    let reuni = assembler(&documents).unwrap();
    let des_originaux = |f: fn(&[u8]) -> Vec<String>| -> Vec<String> {
        documents.iter().flat_map(|d| f(d)).collect()
    };
    let attendus: Vec<Vec<u8>> = documents.iter().flat_map(|d| contenus(d)).collect();
    assert!(attendus.iter().all(|c| c.len() > 500));
    assert!(contenus(&reuni) == attendus, "contenu de page changé");
    assert_eq!(
        sans_numero(polices(&reuni)),
        des_originaux(|d| sans_numero(polices(d)))
    );
    assert_eq!(
        sans_numero(ressources(&reuni)),
        des_originaux(|d| sans_numero(ressources(d)))
    );
    let formats = sans_numero(media_box(&reuni));
    assert_eq!(formats, des_originaux(|d| sans_numero(media_box(d))));
    assert!(
        formats.iter().all(|f| f.starts_with("[0 0 595.2")),
        "{formats:?}"
    );
    assert_eq!(
        textes(&reuni),
        documents.iter().flat_map(|d| textes(d)).collect::<Vec<_>>()
    );
}

/// Les calques des pages sont au catalogue, visibles : une page qui en désigne un absent
/// pourrait s'imprimer blanche.
#[test]
fn calques_nommes_et_visibles() {
    let reuni = assembler(&[facture("F-1", 1), facture("F-2", 40)]).unwrap();
    let doc = Document::load_mem(&reuni).unwrap();
    let calques = doc
        .catalog()
        .and_then(|c| c.get_deref(b"OCProperties", &doc))
        .and_then(Object::as_dict)
        .unwrap();
    let liste = |d: &Dictionary, cle: &[u8]| -> Vec<_> {
        d.get(cle)
            .and_then(Object::as_array)
            .unwrap()
            .iter()
            .map(|o| o.as_reference().unwrap())
            .collect()
    };
    let nommes = liste(calques, b"OCGs");
    assert_eq!(nommes.len(), nombre_de_pages(&reuni));
    assert!(nommes.iter().all(|c| doc.get_dictionary(*c).is_ok()));
    let visibles = calques.get(b"D").and_then(Object::as_dict).unwrap();
    assert_eq!(liste(visibles, b"ON"), nommes);
}

#[test]
fn facture_de_plusieurs_pages() {
    let longue = facture("F-LONGUE", 60);
    let n = nombre_de_pages(&longue);
    assert!(n > 1);
    let reuni = assembler(&[facture("F-A", 1), longue, facture("F-Z", 1)]).unwrap();
    let pages = textes_par_page(&reuni);
    assert_eq!(pages.len(), n + 2);
    for (i, page) in pages.iter().enumerate() {
        let attendu = match i {
            0 => "F-A",
            i if i <= n => "F-LONGUE",
            _ => "F-Z",
        };
        assert!(
            page.iter().any(|(_, _, t)| t.contains(attendu)),
            "page {}",
            i + 1
        );
    }
}

#[test]
fn un_seul_document_rend_ses_octets() {
    let seul = facture("F-1", 2);
    assert!(assembler(std::slice::from_ref(&seul)).unwrap() == seul);
}

/// Le même document deux fois y est deux fois : l'assemblage ne trie ni ne fusionne.
#[test]
fn aucune_page_fusionnee() {
    let f = facture("F-1", 1);
    assert_eq!(nombre_de_pages(&assembler(&[f.clone(), f]).unwrap()), 2);
}

/// Un document illisible, tronqué ou vide arrête tout, seul ou au milieu, et la cause nomme
/// son rang.
#[test]
fn document_illisible_refuse() {
    let bon = facture("F-1", 1);
    let tronque = bon[..bon.len() / 2].to_vec();
    for mauvais in [b"pas un PDF".to_vec(), Vec::new(), tronque] {
        assert!(refus(std::slice::from_ref(&mauvais)).contains("document 1"));
        let cause = refus(&[bon.clone(), mauvais, bon.clone()]);
        assert!(cause.contains("document 2"), "{cause}");
    }
    assert!(refus(&[]).contains("aucun document"));
}

/// `lopdf` écarte en silence un objet illisible : la page ou son contenu manquerait. Chaque
/// objet qu'une page désigne, abîmé tour à tour, doit arrêter l'assemblage.
#[test]
fn objet_perdu_a_la_lecture_refuse() {
    let bon = facture("F-1", 40);
    let doc = Document::load_mem(&bon).unwrap();
    assert!(doc.get_pages().len() > 1);
    let mut vises = Vec::new();
    for page in doc.page_iter() {
        vises.push(page);
        vises.extend(doc.get_page_contents(page));
        vises.extend(doc.get_page_resources(page).1);
    }
    for (numero, generation) in vises {
        let entete = format!("{numero} {generation} obj");
        let debut = (0..bon.len())
            .find(|&i| bon[i..].starts_with(entete.as_bytes()) && bon[i - 1] == b'\n')
            .unwrap_or_else(|| panic!("objet {numero}"));
        let mut abime = bon.clone();
        // L'en-tête de l'objet, à longueur égale : la table des renvois reste juste.
        abime[debut..debut + entete.len()].fill(b'X');
        for lot in [vec![abime.clone()], vec![bon.clone(), abime.clone()]] {
            let seul = lot.len() == 1;
            match assembler(&lot) {
                Err(QrBillError::PdfGeneration(_)) => {}
                // Un document seul rend ses propres octets : rien n'y est perdu.
                Ok(octets) if seul => assert!(octets == abime),
                autre => panic!("objet {numero} : {:?}", autre.map(|o| o.len())),
            }
        }
    }
}
