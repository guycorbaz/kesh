//! Story 80-5b (#223) — l'assemblage de plusieurs PDF en un : toutes les pages, dans
//! l'ordre, au contenu inchangé ; jamais un fichier auquel il manque une page. Données
//! inventées.

use kesh_qrbill::empreinte::{
    media_box, nombre_de_pages, polices, ressources, textes, textes_par_page,
};
use kesh_qrbill::fixtures::piece_de_test;
use kesh_qrbill::{
    Address, AddressType, Currency, InvoiceLinePdf, LinePdfKind, QrBillData, QrBillError,
    QrBillI18n, Reference, generate_qr_bill_pdf,
};
use printpdf::lopdf::{Dictionary, Document, Object, Stream, dictionary};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

/// La case « Recto verso » décochée : le comportement de la 80-5b.
fn assembler(documents: &[Vec<u8>]) -> Result<Vec<u8>, QrBillError> {
    kesh_qrbill::assembler(documents, false)
}

/// Un document chiffré, illisible ou incomplet n'entre dans aucun lot ; une facture de Kesh, si.
#[test]
fn document_chiffre_ou_illisible_ecarte() {
    use kesh_qrbill::verifier_assemblable;
    let bonne = facture("F-1", 1);
    assert!(verifier_assemblable(&bonne).is_ok());
    assert!(verifier_assemblable(b"%PDF-1.7 rien").is_err());

    let cle = || dictionary! { "Filter" => "Standard", "V" => 1, "R" => 2 };
    let chiffrer = |forme: &str| {
        let mut chiffre = Document::load_mem(&bonne).unwrap();
        let entree: Object = match forme {
            "renvoi" => chiffre.add_object(cle()).into(),
            // La norme n'impose pas de renvoi.
            "direct" => cle().into(),
            // L'objet que `lopdf` n'aurait pas su lire : le renvoi ne mène nulle part.
            _ => Object::Reference((chiffre.max_id + 100, 0)),
        };
        chiffre.trailer.set("Encrypt", entree);
        let mut octets = Vec::new();
        chiffre.save_to(&mut octets).unwrap();
        octets
    };
    for forme in ["renvoi", "direct", "renvoi perdu"] {
        let octets = chiffrer(forme);
        assert!(verifier_assemblable(&octets).is_err(), "{forme}");
        assert!(assembler(&[bonne.clone(), octets]).is_err(), "{forme}");
    }
}

/// Une page sans `MediaBox`, ni à elle ni dans l'arbre, n'a pas de format : le document est
/// écarté au contrôle, avant le lot, que la case recto verso soit cochée ou non.
#[test]
fn document_sans_format_de_page_ecarte() {
    use kesh_qrbill::verifier_assemblable;
    let mut doc = Document::load_mem(&facture("F-1", 1)).unwrap();
    let pages: Vec<_> = doc.page_iter().collect();
    for page in pages {
        let fiche = doc.get_dictionary_mut(page).unwrap();
        assert!(fiche.remove(b"MediaBox").is_some(), "à la page même");
    }
    let mut octets = Vec::new();
    doc.save_to(&mut octets).unwrap();
    let Err(QrBillError::PdfGeneration(cause)) = verifier_assemblable(&octets) else {
        panic!("accepté");
    };
    assert!(cause.contains("MediaBox"), "{cause}");
    for lot in [vec![octets.clone()], vec![facture("F-2", 1), octets]] {
        assert!(assembler(&lot).is_err());
        assert!(kesh_qrbill::assembler(&lot, true).is_err());
    }
}

fn assembler_recto_verso(documents: &[Vec<u8>]) -> Vec<u8> {
    kesh_qrbill::assembler(documents, true).expect("assemblage recto verso")
}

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

/// Un PDF dont les pages tiennent leurs attributs de l'arbre : la racine donne `MediaBox` et
/// `Rotate`, le nœud du milieu `Resources` et `CropBox`. La seconde page a son propre
/// `MediaBox`.
fn aux_attributs_herites() -> Vec<u8> {
    let mut doc = Document::with_version("1.5");
    let (racine, milieu) = (doc.new_object_id(), doc.new_object_id());
    let police = doc.add_object(dictionary! {
        "Type" => "Font", "Subtype" => "Type1", "BaseFont" => "Helvetica",
    });
    let mut pages = Vec::new();
    for texte in ["Un", "Deux"] {
        let flux = format!("BT /F1 12 Tf 50 50 Td ({texte}) Tj ET").into_bytes();
        let contenu = doc.add_object(Stream::new(Dictionary::new(), flux));
        let mut page = dictionary! { "Type" => "Page", "Parent" => milieu, "Contents" => contenu };
        if texte == "Deux" {
            page.set("MediaBox", rectangle([0, 0, 300, 200]));
        }
        pages.push(doc.add_object(page).into());
    }
    doc.set_object(
        milieu,
        dictionary! {
            "Type" => "Pages", "Parent" => racine, "Count" => 2, "Kids" => pages,
            "Resources" => dictionary! { "Font" => dictionary! { "F1" => police } },
            "CropBox" => rectangle([10, 10, 90, 90]),
        },
    );
    doc.set_object(
        racine,
        dictionary! {
            "Type" => "Pages", "Count" => 2, "Kids" => vec![milieu.into()],
            "MediaBox" => rectangle([0, 0, 595, 842]), "Rotate" => 90,
        },
    );
    let catalogue = doc.add_object(dictionary! { "Type" => "Catalog", "Pages" => racine });
    doc.trailer.set("Root", catalogue);
    let mut octets = Vec::new();
    doc.save_to(&mut octets).unwrap();
    octets
}

fn rectangle(cotes: [i64; 4]) -> Object {
    Object::Array(cotes.map(Object::from).to_vec())
}

fn cotes(fiche: &Dictionary, cle: &[u8]) -> Vec<i64> {
    let rectangle = fiche.get(cle).and_then(Object::as_array).unwrap();
    rectangle.iter().map(|c| c.as_i64().unwrap()).collect()
}

/// L'arbre des pages d'origine n'est pas repris : ce qu'une page en tenait lui revient, sauf
/// ce qu'elle dit elle-même. Sans quoi elle sortirait sans police, ou à un autre format.
#[test]
fn attributs_herites_portes_par_la_page() {
    let source = aux_attributs_herites();
    let reuni = assembler(&[source.clone(), facture("F-1", 1)]).unwrap();
    assert!(contenus(&reuni)[..2] == contenus(&source));
    let doc = Document::load_mem(&reuni).unwrap();
    let pages: Vec<_> = doc.page_iter().collect();
    assert_eq!(pages.len(), 3);
    for (page, format) in pages.iter().zip([[0, 0, 595, 842], [0, 0, 300, 200]]) {
        let fiche = doc.get_dictionary(*page).unwrap();
        assert_eq!(cotes(fiche, b"MediaBox"), format);
        assert_eq!(cotes(fiche, b"CropBox"), [10, 10, 90, 90]);
        assert_eq!(fiche.get(b"Rotate").and_then(Object::as_i64).unwrap(), 90);
        let police = doc
            .get_dictionary(*page)
            .and_then(|p| p.get_deref(b"Resources", &doc))
            .and_then(Object::as_dict)
            .and_then(|r| r.get_deref(b"Font", &doc))
            .and_then(Object::as_dict)
            .and_then(|f| f.get_deref(b"F1", &doc))
            .and_then(Object::as_dict)
            .unwrap();
        assert_eq!(
            police.get(b"BaseFont").and_then(Object::as_name).unwrap(),
            b"Helvetica"
        );
    }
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

// ---------------------------------------------------------------------------
// Story 80-7 (#223) — recto verso : chaque facture sur ses feuilles, le bulletin au recto
// ---------------------------------------------------------------------------

/// Une facture de `n` pages exactement, au numéro `numero`.
fn de_pages(numero: &str, n: usize) -> Vec<u8> {
    let pdf = (1..400)
        .map(|lignes| facture(numero, lignes))
        .find(|pdf| nombre_de_pages(pdf) >= n)
        .expect("assez de lignes");
    assert_eq!(nombre_de_pages(&pdf), n, "{numero}");
    pdf
}

/// Les factures de 1, 2, 3 et 4 pages.
fn de_une_a_quatre_pages() -> [Vec<u8>; 4] {
    [1, 2, 3, 4].map(|n| de_pages(&format!("F-{n}P"), n))
}

/// L'attendu d'un fichier : `(rang de la facture, page)`, `None` pour une page blanche,
/// traduit en flux de contenu.
fn attendu(documents: &[&[u8]], suite: &[Option<(usize, usize)>]) -> Vec<Vec<u8>> {
    suite
        .iter()
        .map(|p| p.map_or_else(Vec::new, |(d, page)| contenus(documents[d])[page].clone()))
        .collect()
}

const B: Option<(usize, usize)> = None;

fn p(document: usize, page: usize) -> Option<(usize, usize)> {
    Some((document, page))
}

/// Les rangs comparés un à un, pour qu'un écart se lise.
fn exiger_la_suite(octets: &[u8], attendu: &[Vec<u8>]) {
    let lus = contenus(octets);
    let blancs = |c: &[Vec<u8>]| c.iter().map(Vec::is_empty).collect::<Vec<_>>();
    assert_eq!(blancs(&lus), blancs(attendu), "places des pages blanches");
    assert!(lus == attendu, "ordre ou contenu des pages");
}

/// M1, M2, M3, M10 — `1, B, 2a, B, 2b, B, 3a, 3b, 3c, B, 4a, 4b, 4c, B, 4d`.
#[test]
fn recto_verso_ordre_1_2_3_4() {
    let [un, deux, trois, quatre] = de_une_a_quatre_pages();
    let reuni = assembler_recto_verso(&[un.clone(), deux.clone(), trois.clone(), quatre.clone()]);
    let suite = [
        p(0, 0),
        B,
        p(1, 0),
        B,
        p(1, 1),
        B,
        p(2, 0),
        p(2, 1),
        p(2, 2),
        B,
        p(3, 0),
        p(3, 1),
        p(3, 2),
        B,
        p(3, 3),
    ];
    exiger_la_suite(&reuni, &attendu(&[&un, &deux, &trois, &quatre], &suite));
}

/// M1 — `4a, 4b, 4c, B, 4d, B, 3a, 3b, 3c, B, 2a, B, 2b, B, 1` : rien après la dernière.
#[test]
fn recto_verso_ordre_4_3_2_1() {
    let [un, deux, trois, quatre] = de_une_a_quatre_pages();
    let reuni = assembler_recto_verso(&[quatre.clone(), trois.clone(), deux.clone(), un.clone()]);
    let suite = [
        p(0, 0),
        p(0, 1),
        p(0, 2),
        B,
        p(0, 3),
        B,
        p(1, 0),
        p(1, 1),
        p(1, 2),
        B,
        p(2, 0),
        B,
        p(2, 1),
        B,
        p(3, 0),
    ];
    exiger_la_suite(&reuni, &attendu(&[&quatre, &trois, &deux, &un], &suite));
}

/// M4 — un document seul suit la même règle : ses octets s'il est impair, réassemblé sinon.
#[test]
fn recto_verso_un_seul_document() {
    let [un, deux, trois, quatre] = de_une_a_quatre_pages();
    for impair in [&un, &trois] {
        assert!(assembler_recto_verso(std::slice::from_ref(impair)) == *impair);
    }
    let reuni = assembler_recto_verso(std::slice::from_ref(&deux));
    exiger_la_suite(&reuni, &attendu(&[&deux], &[p(0, 0), B, p(0, 1)]));
    let reuni = assembler_recto_verso(std::slice::from_ref(&quatre));
    let suite = [p(0, 0), p(0, 1), p(0, 2), B, p(0, 3)];
    exiger_la_suite(&reuni, &attendu(&[&quatre], &suite));
}

/// M6, M7 — la page blanche : aucun contenu, des ressources vides, le format de la page qui
/// la précède (A4), et un objet à elle.
#[test]
fn page_blanche_vide_et_a4() {
    let [un, deux, ..] = de_une_a_quatre_pages();
    let reuni = assembler_recto_verso(&[un, deux]);
    let doc = Document::load_mem(&reuni).unwrap();
    let pages: Vec<_> = doc.page_iter().collect();
    assert_eq!(pages.len(), 5);
    let blanches = [1, 3];
    for &i in &blanches {
        let fiche = doc.get_dictionary(pages[i]).unwrap();
        assert!(fiche.get(b"Contents").is_err(), "page {}", i + 1);
        let ressources = fiche.get(b"Resources").and_then(Object::as_dict);
        assert!(ressources.unwrap().is_empty(), "page {}", i + 1);
        let format = fiche.get(b"MediaBox").expect("MediaBox");
        let avant = doc.get_dictionary(pages[i - 1]).unwrap();
        assert_eq!(
            format!("{format:?}"),
            format!("{:?}", avant.get(b"MediaBox").unwrap())
        );
    }
    assert_ne!(pages[1], pages[3], "un objet neuf à chaque fois");
    let formats = sans_numero(media_box(&reuni));
    assert_eq!(formats.len(), 5);
    assert!(
        formats.iter().all(|f| f.starts_with("[0 0 595.2")),
        "{formats:?}"
    );
}

/// La page blanche a la taille **visible** de la page qui la précède, non de la première du
/// fichier : `MediaBox`, `CropBox` et `Rotate`. L'original d'un autre outil, ici de deux
/// pages de formats différents, tournées et rognées.
#[test]
fn page_blanche_au_format_visible_de_la_precedente() {
    let original = aux_attributs_herites();
    let reuni = assembler_recto_verso(&[original, facture("F-1", 1)]);
    let doc = Document::load_mem(&reuni).unwrap();
    let pages: Vec<_> = doc.page_iter().collect();
    assert_eq!(pages.len(), 5, "1, B, 2, B, facture");
    for (i, format) in [(1, [0, 0, 595, 842]), (3, [0, 0, 300, 200])] {
        let fiche = doc.get_dictionary(pages[i]).unwrap();
        assert!(fiche.get(b"Contents").is_err(), "page {}", i + 1);
        assert_eq!(cotes(fiche, b"MediaBox"), format, "page {}", i + 1);
        assert_eq!(cotes(fiche, b"CropBox"), [10, 10, 90, 90], "page {}", i + 1);
        let rotation = fiche.get(b"Rotate").and_then(Object::as_i64);
        assert_eq!(rotation.ok(), Some(90), "page {}", i + 1);
    }
}
