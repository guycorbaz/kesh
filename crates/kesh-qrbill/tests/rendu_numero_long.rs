//! Story 108-6 (#293) — un numéro de facture ou d'avoir long ne déborde plus du bloc de
//! métadonnées du PDF : la ligne « libellé: numéro » (et « libellé: référence d'origine »)
//! se coupe en largeur sur plusieurs lignes, sans rien perdre.
//!
//! Les références de `tests/fixtures/avant-108-6/` ont été capturées **avant** tout
//! changement de `pdf.rs` (étape 0 de la fiche), par
//! `KESH_REFERENCES=ecrire cargo test -p kesh-qrbill --test rendu_numero_long -- --ignored capturer`,
//! puis relues par `KESH_REFERENCES=comparer`. Elles ne se régénèrent pas.
//!
//! Exception unique, à la fusion de la release 0.29.0 (Epic 85, décision de Guy du
//! 2026-12-23) : le rendu de l'Epic 85 (le pied, la pagination de la 85-11) change toute la
//! page ; les références ont été **recapturées sur le `pdf.rs` de l'Epic 85 d'avant la
//! 108-6**, par la même commande, `pdf.rs` remis ensuite dans son état fusionné. Leur
//! `sources.sha256` nomme ce `pdf.rs`-là.
//!
//! Story 120-6b (#1423, #1399) : les montants s'alignent à droite, sans recapture. Un rendu se
//! compare après `montants_ramenes_a_gauche`, qui défait ce seul déplacement ([`pdf_du_scenario`]) ;
//! une capture et la recette visuelle écrivent le vrai rendu ([`scenarios`]).
//!
//! ⛔ Les scénarios ne changent pas après la capture. Les constantes privées de `pdf.rs`
//! (`META_LARGEUR`, `META_LINE_STEP`, `TABLEAU_Y_SUITE`) s'écrivent ici **en littéraux** : un
//! test qui les lirait suivrait leur mutation. Seule `largeur_mm`, publique, s'importe.
//! Données inventées. Libellés fr-CH et de-CH recopiés de
//! `crates/kesh-i18n/locales/{fr-CH,de-CH}/messages.ftl` (`kesh-qrbill` ne dépend pas de
//! `kesh-i18n`).

use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use kesh_qrbill::empreinte::{
    Empreinte, ModeReferences, ecrire_ou_comparer, ecrire_sans_ecraser, empreinte, mode_references,
    nombre_de_pages, sources_sha256, textes_par_page,
};
use kesh_qrbill::fixtures::{EN_TETES_ANGLAIS, montants_ramenes_a_gauche, piece_de_test};
use kesh_qrbill::{
    Address, AddressType, Currency, InvoiceLinePdf, InvoicePdfData, LinePdfKind, QrBillData,
    QrBillI18n, Reference, generate_credit_note_pdf_with_date, generate_qr_bill_pdf_with_date,
    largeur_mm, validation::build_qrr,
};
use printpdf::OffsetDateTime;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

/// La largeur du bloc de droite : 70 mm de `x = 120` à la marge de 190 mm.
const LARGEUR_BLOC: f32 = 70.0;
/// Le pas entre deux lignes du bloc.
const PAS: f32 = 4.5;
/// La marge droite de la feuille.
const MARGE_DROITE: f32 = 190.0;
/// L'abscisse du bloc de droite.
const X_BLOC: f32 = 120.0;
/// Ordonnée des en-têtes de colonnes d'une page de suite.
const TABLEAU_Y_SUITE: f32 = 257.0;
/// Ordonnée du haut du tableau d'une première page.
const TABLEAU_Y: f32 = 167.0;
/// Le séparateur de la section de paiement.
const SEP_Y: f32 = 105.0;

const SOURCES_DU_RENDU: &[&str] = &[
    "crates/kesh-qrbill/src/pdf.rs",
    "crates/kesh-qrbill/src/types.rs",
    "crates/kesh-qrbill/src/largeurs.rs",
    "crates/kesh-qrbill/src/texte.rs",
    "crates/kesh-qrbill/src/generator.rs",
    "crates/kesh-qrbill/src/validation.rs",
    "crates/kesh-qrbill/src/parser.rs",
];

fn racine_du_depot() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../..")
        .canonicalize()
        .expect("racine du dépôt")
}

fn dossier_des_references() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/avant-108-6")
}

fn date_figee() -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(1_767_225_600).expect("timestamp valide")
}

fn proche(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

/// La langue du libellé.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Langue {
    /// Le repli anglais de `QrBillI18n::default()`.
    En,
    Fr,
    De,
}

/// Les libellés d'une pièce ; `avoir` pose le titre et le libellé du numéro d'un avoir.
fn i18n(langue: Langue, avoir: bool) -> QrBillI18n {
    let mut i = QrBillI18n::default();
    match langue {
        Langue::En => {
            if avoir {
                i.entries.insert("invoice-pdf-title", "Credit note".into());
                i.entries
                    .insert("invoice-pdf-number", "Credit note number".into());
            }
        }
        Langue::Fr => {
            i.entries
                .insert("invoice-pdf-number", "N° de facture".into());
            i.entries.insert(
                "invoice-pdf-origin-reference",
                "Réf. facture d'origine".into(),
            );
            i.entries
                .insert("invoice-pdf-client-number", "N° client".into());
            if avoir {
                i.entries.insert("invoice-pdf-title", "Avoir".into());
                i.entries.insert("invoice-pdf-number", "N° d'avoir".into());
            }
        }
        Langue::De => {
            i.entries
                .insert("invoice-pdf-number", "Rechnungsnummer".into());
            i.entries.insert(
                "invoice-pdf-origin-reference",
                "Ref. Originalrechnung".into(),
            );
            i.entries
                .insert("invoice-pdf-client-number", "Kundennummer".into());
            if avoir {
                i.entries.insert("invoice-pdf-title", "Gutschrift".into());
                i.entries
                    .insert("invoice-pdf-number", "Gutschriftnummer".into());
            }
        }
    }
    i
}

fn adresse(nom: &str) -> Address {
    Address {
        address_type: AddressType::Structured,
        name: nom.into(),
        line1: "Rue du Lac".into(),
        line2: "1268".into(),
        postal_code: "2501".into(),
        town: "Biel".into(),
        country: "CH".into(),
    }
}

/// `n` lignes chiffrées « Prestation 001 »…, de montant `10 + i`, sans TVA.
fn prestations(n: usize) -> Vec<InvoiceLinePdf> {
    (1..=n)
        .map(|i| InvoiceLinePdf {
            kind: LinePdfKind::Priced,
            description: format!("Prestation {i:03}"),
            quantity: dec!(1),
            unit_price: Decimal::from(10 + i as i64),
            vat_rate: Decimal::ZERO,
            line_total: Decimal::from(10 + i as i64),
        })
        .collect()
}

/// Une pièce de démonstration : `n` lignes, le numéro donné, au plus un n° de client et une
/// référence d'origine.
fn piece(numero: &str, n: usize) -> (QrBillData, InvoicePdfData) {
    let lignes = prestations(n);
    let total: Decimal = lignes.iter().map(|l| l.line_total).sum();
    let data = QrBillData {
        creditor_iban: "CH4431999123000889012".into(),
        creditor: adresse("Robert Schneider SA"),
        ultimate_debtor: Some(adresse("Pia Rutschmann")),
        amount: Some(total.round_dp(2)),
        currency: Currency::Chf,
        reference: Reference::Qrr(build_qrr(1, 42).expect("QRR")),
        unstructured_message: Some("Facture".into()),
        billing_information: None,
    };
    let invoice = InvoicePdfData {
        invoice_number: numero.into(),
        invoice_date: NaiveDate::from_ymd_opt(2026, 4, 14).unwrap(),
        due_date: NaiveDate::from_ymd_opt(2026, 5, 14),
        payment_terms: Some("30 jours net".into()),
        creditor_name: "Robert Schneider SA".into(),
        creditor_address_lines: vec!["Rue du Lac 1268".into(), "2501 Biel".into()],
        creditor_ide: Some("CHE-123.456.789 TVA".into()),
        creditor_phone: None,
        creditor_email: None,
        creditor_website: None,
        debtor_name: "Pia Rutschmann".into(),
        debtor_address_lines: vec!["Marktgasse 28".into(), "9400 Rorschach".into()],
        debtor_client_number: None,
        // Reprise de la 0.28.0 dans la branche des documents codés (Epic 85) : le pied et les
        // champs de TVA viennent de la pièce de test (lignes sans TVA, sans arrondi).
        ..piece_de_test(lignes)
    };
    (data, invoice)
}

fn facture(numero: &str, n: usize, langue: Langue) -> Vec<u8> {
    let (data, inv) = piece(numero, n);
    generate_qr_bill_pdf_with_date(&data, &inv, &i18n(langue, false), date_figee())
        .expect("rendu de la facture")
}

fn avoir(numero: &str, origine: &str, client: Option<&str>, langue: Langue) -> Vec<u8> {
    let (_, mut inv) = piece(numero, 3);
    inv.origin_reference = Some(origine.into());
    inv.debtor_client_number = client.map(Into::into);
    inv.due_date = None;
    inv.payment_terms = None;
    generate_credit_note_pdf_with_date(&inv, &i18n(langue, true), date_figee())
        .expect("rendu de l'avoir")
}

// ----- Les numéros des scénarios -----

/// N3 : « Invoice number: <N3> » mesure 69,89 mm, la plus large ligne qui tient.
const NUMERO_N3: &str = "F-123456789012345678901234-";
/// N4 : N3 plus un caractère, 71,66 mm : se coupe.
const NUMERO_N4: &str = "F-123456789012345678901234-5";
const NUMERO_N5: &str = "FACTURE-CLIENT-2026-0001";
const NUMERO_N6: &str = "1234567890123456789012345678901234567890123456789012345678901234";
/// Nombre de lignes qui donne deux pages à N2.
const LIGNES_N2: usize = 25;
/// Nombre de lignes qui donne plusieurs pages à N8.
const LIGNES_N8: usize = 80;

fn n8_numero() -> String {
    "W".repeat(40)
}

fn n7_origine() -> String {
    // 64 caractères, du jeu du format de numérotation.
    format!("FACTURE-CLIENT-2026-{}", "0123456789".repeat(5))
        .chars()
        .take(64)
        .collect()
}

/// Les scénarios : `(nom, octets du PDF)`.
fn scenarios() -> Vec<(&'static str, Vec<u8>)> {
    vec![
        ("N1-numero-court", facture("F-2026-0042", 3, Langue::En)),
        (
            "N2-espaces-doubles",
            facture("F-2026  0042", LIGNES_N2, Langue::En),
        ),
        ("N3-frontiere", facture(NUMERO_N3, 3, Langue::En)),
        ("N4-frontiere-plus-un", facture(NUMERO_N4, 3, Langue::En)),
        ("N5-fr", facture(NUMERO_N5, 3, Langue::Fr)),
        ("N5-de", facture(NUMERO_N5, 3, Langue::De)),
        ("N6-fr", facture(NUMERO_N6, 3, Langue::Fr)),
        ("N6-de", facture(NUMERO_N6, 3, Langue::De)),
        (
            "N7-avoir-reference-longue",
            avoir("AV-2026-0001", &n7_origine(), None, Langue::Fr),
        ),
        (
            "N7-avoir-pire-cas",
            avoir(
                &"W".repeat(64),
                &"W".repeat(64),
                Some("Client 123"),
                Langue::De,
            ),
        ),
        (
            "N8-plusieurs-pages",
            facture(&n8_numero(), LIGNES_N8, Langue::En),
        ),
    ]
}

/// Le vrai rendu d'un scénario, tel qu'une capture l'écrit.
fn vrai_rendu(nom: &str) -> Vec<u8> {
    scenarios()
        .into_iter()
        .find(|(n, _)| *n == nom)
        .map(|(_, p)| p)
        .unwrap_or_else(|| panic!("scénario {nom}"))
}

/// Le rendu d'un scénario, montants ramenés à leur abscisse d'avant la 120-6b : ce qui se
/// compare aux références. Les en-têtes de colonnes sont anglais dans toutes les langues de ce
/// fichier ([`i18n`] ne traduit que les libellés du bloc de droite).
fn pdf_du_scenario(nom: &str) -> Vec<u8> {
    montants_ramenes_a_gauche(&vrai_rendu(nom), EN_TETES_ANGLAIS)
}

fn reference(nom: &str) -> Empreinte {
    let texte = std::fs::read_to_string(dossier_des_references().join(format!("{nom}.empreinte")))
        .unwrap_or_else(|e| panic!("référence {nom} : {e}"));
    Empreinte::relire(&texte).expect("empreinte relue")
}

/// Compare le rendu d'aujourd'hui à la référence de `nom` : écarts (vide : identique).
fn ecarts(nom: &str) -> Vec<String> {
    let obtenue = empreinte(&pdf_du_scenario(nom));
    ecrire_ou_comparer(
        ModeReferences::Comparer,
        &dossier_des_references().join(format!("{nom}.empreinte")),
        &obtenue,
    )
}

// ----- Capture (étape 0, hors CI) -----

#[test]
#[ignore = "capture des références d'avant la 108-6 : KESH_REFERENCES=ecrire|comparer"]
fn capturer() {
    let mode = mode_references();
    let mut tous = Vec::new();
    for (nom, pdf) in scenarios() {
        let obtenue = match mode {
            ModeReferences::Ecrire => empreinte(&pdf),
            ModeReferences::Comparer => {
                empreinte(&montants_ramenes_a_gauche(&pdf, EN_TETES_ANGLAIS))
            }
        };
        if mode == ModeReferences::Ecrire {
            let second = empreinte(&vrai_rendu(nom));
            assert_eq!(obtenue, second, "{nom} : deux rendus, deux empreintes");
        }
        let chemin = dossier_des_references().join(format!("{nom}.empreinte"));
        for e in ecrire_ou_comparer(mode, &chemin, &obtenue) {
            tous.push(format!("{nom} : {e}"));
        }
    }
    if mode == ModeReferences::Ecrire {
        ecrire_sans_ecraser(
            &dossier_des_references().join("sources.sha256"),
            &sources_sha256(&racine_du_depot(), SOURCES_DU_RENDU),
        );
    }
    assert!(tous.is_empty(), "écarts :\n{}", tous.join("\n"));
}

// ----- Outils d'extraction -----

type Texte = (f32, f32, String);

/// Un texte du bloc de droite : abscisse 120 mm, sous le titre, au-dessus du séparateur.
fn dans_le_bloc(t: &Texte) -> bool {
    proche(t.0, X_BLOC) && t.1 < 275.0 && t.1 > SEP_Y
}

fn sans_espaces(s: &str) -> String {
    s.chars().filter(|c| *c != ' ').collect()
}

/// Les textes du bloc de la page 1, et ceux de la page de suite (ordonnée > 271), de la
/// référence (liste plate de toutes les pages).
fn bloc_de_la_reference(nom: &str) -> (Vec<Texte>, Vec<Texte>) {
    let r = reference(nom);
    let tous: Vec<Texte> = r
        .textes
        .iter()
        .filter(|t| dans_le_bloc(t))
        .cloned()
        .collect();
    let page1 = tous.iter().filter(|t| t.1 <= 271.0).cloned().collect();
    let court = tous.iter().filter(|t| t.1 > 271.0).cloned().collect();
    (page1, court)
}

/// Les textes hors du bloc, de la référence et du rendu d'aujourd'hui, triés : égaux (AC5).
fn verifier_hors_bloc(nom: &str, pdf: &[u8]) {
    let tri = |a: &Texte, b: &Texte| {
        b.1.total_cmp(&a.1)
            .then(a.0.total_cmp(&b.0))
            .then(a.2.cmp(&b.2))
    };
    let r = reference(nom);
    let obtenue = empreinte(pdf);
    assert_eq!(obtenue.pages, r.pages, "{nom} : pages");
    assert_eq!(obtenue.media_box, r.media_box, "{nom} : MediaBox");
    assert_eq!(obtenue.polices, r.polices, "{nom} : polices");
    assert_eq!(obtenue.ressources, r.ressources, "{nom} : ressources");
    let mut attendus: Vec<Texte> = r
        .textes
        .iter()
        .filter(|t| !dans_le_bloc(t))
        .cloned()
        .collect();
    let mut obtenus: Vec<Texte> = obtenue
        .textes
        .iter()
        .filter(|t| !dans_le_bloc(t))
        .cloned()
        .collect();
    attendus.sort_by(tri);
    obtenus.sort_by(tri);
    assert_eq!(
        attendus.len(),
        obtenus.len(),
        "{nom} : nombre de textes hors bloc"
    );
    for (a, o) in attendus.iter().zip(&obtenus) {
        assert!(
            proche(a.0, o.0) && proche(a.1, o.1) && a.2 == o.2,
            "{nom} : attendu {a:?}, obtenu {o:?}"
        );
    }
}

/// Les textes du bloc de la page `p` (0 : première page) du rendu, du haut vers le bas.
fn bloc_du_rendu(pdf: &[u8], p: usize) -> Vec<Texte> {
    let mut v: Vec<Texte> = textes_par_page(pdf)[p]
        .iter()
        .filter(|t| dans_le_bloc(t))
        .cloned()
        .collect();
    v.sort_by(|a, b| b.1.total_cmp(&a.1));
    v
}

/// Le contrôle commun de l'AC2 pour le bloc de la page 1 : lignes de 70 mm au plus, finissant
/// à 190 mm au plus ; premier texte et ordonnées au pas ; jointure (sans espaces) égale à
/// celle de la référence ; `en_plus` lignes de plus que la référence, dont la dernière
/// descend d'exactement `en_plus` pas. Rend le bloc obtenu.
fn verifier_coupe_page_1(nom: &str, pdf: &[u8], en_plus: usize) -> Vec<Texte> {
    let (avant, _) = bloc_de_la_reference(nom);
    let apres = bloc_du_rendu(pdf, 0);
    assert_eq!(
        apres.len(),
        avant.len() + en_plus,
        "{nom} : lignes {apres:?}"
    );
    for (i, (_, y, t)) in apres.iter().enumerate() {
        assert!(
            largeur_mm(t, 9.0, false) <= LARGEUR_BLOC + 0.01,
            "{nom} : « {t} » ({} mm) plus large que 70 mm",
            largeur_mm(t, 9.0, false)
        );
        assert!(
            X_BLOC + largeur_mm(t, 9.0, false) <= MARGE_DROITE + 0.01,
            "{nom} : « {t} » sort de la marge"
        );
        assert!(
            proche(*y, avant[0].1 - PAS * i as f32),
            "{nom} : ligne {i} à {y}"
        );
    }
    let joint = |v: &[Texte]| sans_espaces(&v.iter().map(|t| t.2.as_str()).collect::<String>());
    assert_eq!(joint(&apres), joint(&avant), "{nom} : rien ne se perd");
    // Les lignes d'après (date, échéance) : la dernière descend d'exactement `en_plus` pas.
    let derniere_avant = avant.last().unwrap();
    let derniere_apres = apres.last().unwrap();
    if largeur_mm(&derniere_avant.2, 9.0, false) <= LARGEUR_BLOC {
        assert_eq!(derniere_avant.2, derniere_apres.2, "{nom} : dernière ligne");
    }
    assert!(
        proche(derniere_apres.1, derniere_avant.1 - PAS * en_plus as f32),
        "{nom} : dernière ligne à {} au lieu de {}",
        derniere_apres.1,
        derniere_avant.1 - PAS * en_plus as f32
    );
    apres
}

// ----- AC1 : ce qui tient ne change pas -----

#[test]
fn n1_reste_identique() {
    assert!(ecarts("N1-numero-court").is_empty());
}

#[test]
fn n2_espaces_doubles_restent_identiques() {
    // Rendu sur deux pages : l'en-tête court garde aussi les espaces doubles (M10).
    assert_eq!(nombre_de_pages(&pdf_du_scenario("N2-espaces-doubles")), 2);
    let e = ecarts("N2-espaces-doubles");
    assert!(e.is_empty(), "{e:?}");
    let pdf = pdf_du_scenario("N2-espaces-doubles");
    let pages = textes_par_page(&pdf);
    assert!(
        pages[1]
            .iter()
            .any(|t| t.2 == "Invoice number: F-2026  0042"),
        "l'en-tête court garde l'espace double"
    );
}

#[test]
fn n3_la_frontiere_reste_identique() {
    let w = largeur_mm(&format!("Invoice number: {NUMERO_N3}"), 9.0, false);
    assert!(w > LARGEUR_BLOC - 0.5 && w <= LARGEUR_BLOC, "N3 : {w} mm");
    assert!(ecarts("N3-frontiere").is_empty());
}

#[test]
fn n5_fr_reste_identique() {
    let w = largeur_mm(&format!("N° de facture: {NUMERO_N5}"), 9.0, false);
    assert!(w <= LARGEUR_BLOC, "N5-fr : {w} mm");
    assert!(ecarts("N5-fr").is_empty());
}

// ----- AC2 : la ligne qui déborde se coupe -----

#[test]
fn n4_les_lignes_suivantes_descendent_d_autant() {
    let w = largeur_mm(&format!("Invoice number: {NUMERO_N4}"), 9.0, false);
    assert!(w > LARGEUR_BLOC, "N4 : {w} mm");
    let pdf = pdf_du_scenario("N4-frontiere-plus-un");
    let bloc = verifier_coupe_page_1("N4-frontiere-plus-un", &pdf, 1);
    assert_eq!(bloc[0].2, "Invoice number:");
    assert_eq!(bloc[1].2, NUMERO_N4);
    verifier_hors_bloc("N4-frontiere-plus-un", &pdf);
}

#[test]
fn n5_de_se_coupe() {
    let w = largeur_mm(&format!("Rechnungsnummer: {NUMERO_N5}"), 9.0, false);
    assert!(w > LARGEUR_BLOC, "N5-de : {w} mm");
    let pdf = pdf_du_scenario("N5-de");
    let bloc = verifier_coupe_page_1("N5-de", &pdf, 1);
    assert_eq!(bloc[0].2, "Rechnungsnummer:");
    assert_eq!(bloc[1].2, NUMERO_N5);
    verifier_hors_bloc("N5-de", &pdf);
}

#[test]
fn n6_soixante_quatre_chiffres_se_coupent_en_trois_lignes_dans_les_deux_langues() {
    for nom in ["N6-fr", "N6-de"] {
        let pdf = pdf_du_scenario(nom);
        let bloc = verifier_coupe_page_1(nom, &pdf, 2);
        assert!(bloc[0].2.ends_with(':'), "{nom} : libellé seul");
        let numero = format!("{}{}", bloc[1].2, bloc[2].2);
        assert_eq!(
            numero, NUMERO_N6,
            "{nom} : le numéro entier, sans espace ajouté"
        );
        verifier_hors_bloc(nom, &pdf);
    }
}

// ----- AC3 : l'avoir -----

#[test]
fn n7_la_reference_d_origine_longue_se_coupe() {
    let pdf = pdf_du_scenario("N7-avoir-reference-longue");
    let bloc = verifier_coupe_page_1("N7-avoir-reference-longue", &pdf, 2);
    let joint: String = bloc.iter().map(|t| t.2.as_str()).collect();
    assert!(joint.contains(&n7_origine()[..20]));
    verifier_hors_bloc("N7-avoir-reference-longue", &pdf);
}

#[test]
fn n7_le_pire_cas_tient_au_dessus_du_tableau() {
    let pdf = pdf_du_scenario("N7-avoir-pire-cas");
    let (avant, _) = bloc_de_la_reference("N7-avoir-pire-cas");
    assert_eq!(
        avant.len(),
        4,
        "numéro, client, date, référence : {avant:?}"
    );
    // Quatre lignes de numéro, une de client, une de date, quatre de référence : dix.
    let bloc = verifier_coupe_page_1("N7-avoir-pire-cas", &pdf, 6);
    assert_eq!(bloc.len(), 10);
    let derniere = bloc.last().unwrap().1;
    assert!(proche(derniere, 229.5), "dernière ligne à {derniere}");
    assert!(derniere > TABLEAU_Y, "au-dessus du tableau");
    verifier_hors_bloc("N7-avoir-pire-cas", &pdf);
}

// ----- AC4 : les pages de suite -----

#[test]
fn n8_en_tete_court_coupe_en_trois_lignes() {
    let pdf = pdf_du_scenario("N8-plusieurs-pages");
    assert!(nombre_de_pages(&pdf) >= 2);
    let page = &textes_par_page(&pdf)[1];
    let mut court: Vec<&Texte> = page
        .iter()
        .filter(|t| proche(t.0, X_BLOC) && t.1 < 275.0 && t.1 > TABLEAU_Y_SUITE - 20.0)
        .collect();
    court.sort_by(|a, b| b.1.total_cmp(&a.1));
    assert_eq!(court.len(), 3, "{court:?}");
    for (i, (x, y, t)) in court.iter().map(|t| (t.0, t.1, &t.2)).enumerate() {
        assert!(
            x + largeur_mm(t, 9.0, false) <= MARGE_DROITE + 0.01,
            "« {t} » sort de la marge"
        );
        assert!(
            largeur_mm(t, 9.0, false) <= LARGEUR_BLOC + 0.01,
            "« {t} » plus large que 70 mm"
        );
        assert!(proche(y, 272.0 - PAS * i as f32), "ligne {i} à {y}");
        assert!(
            y >= TABLEAU_Y_SUITE + PAS,
            "ligne {i} sur les en-têtes de colonnes"
        );
    }
    assert_eq!(court[0].2, "Invoice number:");
    let numero = format!("{}{}", court[1].2, court[2].2);
    assert_eq!(numero, n8_numero());
    // La page 1 : même coupe, et rien d'autre ne bouge hors du bloc.
    verifier_coupe_page_1("N8-plusieurs-pages", &pdf, 2);
    // Hors bloc : le bloc de la page de suite est dans la sélection, comparé à part.
    verifier_hors_bloc("N8-plusieurs-pages", &pdf);
}

// ----- Recette visuelle (hors CI) -----

/// Écrit les PDF des scénarios dans `KESH_PDF_DIR` (recette visuelle avant/après).
#[test]
#[ignore = "recette visuelle : KESH_PDF_DIR=<dossier>"]
fn ecrire_les_pdf() {
    let dossier = std::env::var("KESH_PDF_DIR").expect("KESH_PDF_DIR");
    std::fs::create_dir_all(&dossier).unwrap();
    for (nom, pdf) in scenarios() {
        std::fs::write(Path::new(&dossier).join(format!("{nom}.pdf")), pdf).unwrap();
    }
}
