//! Story 66-1a (#1771) — la QR-facture **spécimen** de l'e-mail d'essai (AC7 (b), AC8).
//!
//! - le spécimen ne diffère de la facture **que** par le bloc `q … Q` du filigrane
//!   (opérations comparées, le bloc retiré) : le chemin des factures n'est pas touché ;
//! - le filigrane est dans la partie haute, par `Tm`, montant, sans `Td`, avant le contenu,
//!   gris **dans** son encadrement, et le texte de la facture garde sa couleur ;
//! - la clé `invoice-pdf-specimen` est appariée à son repli anglais.

use std::collections::HashMap;

use chrono::NaiveDate;
use kesh_qrbill::analyse_filigrane::{
    bloc_du_filigrane, couleur_de_remplissage_avant, en_texte, premier_tj_hors, sans,
};
use kesh_qrbill::empreinte::operations;
use kesh_qrbill::fixtures::piece_de_test;
use kesh_qrbill::types::I18N_KEYS;
use kesh_qrbill::{
    Address, AddressType, Currency, InvoiceLinePdf, InvoicePdfData, LinePdfKind, QrBillData,
    QrBillI18n, Reference, generate_qr_bill_pdf_with_date, generate_specimen_qr_bill_pdf_with_date,
};
use printpdf::OffsetDateTime;
use rust_decimal_macros::dec;

/// La hauteur de la section de paiement, en mm (SIX : 105 mm).
const SEP_Y_MM: f32 = 105.0;

fn date_figee() -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(1_767_225_600).expect("timestamp valide")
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

fn donnees() -> (QrBillData, InvoicePdfData) {
    let data = QrBillData {
        creditor_iban: "CH4431999123000889012".into(),
        creditor: adresse("Robert Schneider SA"),
        ultimate_debtor: Some(adresse("Client Exemple Sàrl")),
        amount: Some(dec!(108.10)),
        currency: Currency::Chf,
        reference: Reference::Qrr("210000000003139471430009017".into()),
        unstructured_message: Some("Spécimen - ne pas payer".into()),
        billing_information: None,
    };
    let invoice = InvoicePdfData {
        invoice_number: "SP-1".into(),
        invoice_date: NaiveDate::from_ymd_opt(2026, 11, 28).unwrap(),
        due_date: NaiveDate::from_ymd_opt(2026, 12, 28),
        creditor_name: "Robert Schneider SA".into(),
        creditor_address_lines: vec!["Rue du Lac 1268".into(), "2501 Biel".into()],
        debtor_name: "Client Exemple Sàrl".into(),
        debtor_address_lines: vec!["Rue du Lac 1268".into(), "2501 Biel".into()],
        ..piece_de_test(vec![InvoiceLinePdf {
            kind: LinePdfKind::Priced,
            description: "Prestation".into(),
            quantity: dec!(1),
            unit_price: dec!(100.00),
            vat_rate: dec!(8.10),
            line_total: dec!(100.00),
        }])
    };
    (data, invoice)
}

fn i18n_avec(libelle: &str) -> QrBillI18n {
    let mut entrees: HashMap<&'static str, String> = HashMap::new();
    entrees.insert("invoice-pdf-specimen", libelle.to_string());
    QrBillI18n::new(entrees)
}

/// AC8 — mêmes entrées : le spécimen et la facture ne diffèrent que par le bloc du
/// filigrane, retiré du spécimen. Tue la mutation « filigrane appliqué aussi à
/// `generate_qr_bill_pdf` » (la facture porterait alors le bloc) et toute autre
/// divergence du dessin.
#[test]
fn le_specimen_ne_differe_de_la_facture_que_par_le_filigrane() {
    let (data, invoice) = donnees();
    let i18n = i18n_avec("SPÉCIMEN");
    let facture = operations(
        &generate_qr_bill_pdf_with_date(&data, &invoice, &i18n, date_figee()).expect("facture"),
    );
    let specimen = operations(
        &generate_specimen_qr_bill_pdf_with_date(&data, &invoice, &i18n, date_figee())
            .expect("spécimen"),
    );
    let bloc = bloc_du_filigrane(&specimen, "SPÉCIMEN").expect("filigrane présent");
    assert!(bloc.tm.is_some(), "le filigrane se place par Tm");
    assert!(
        bloc_du_filigrane(&facture, "SPÉCIMEN").is_none(),
        "la facture ne porte aucun filigrane"
    );
    assert_eq!(
        sans(&specimen, &bloc.etendue()),
        en_texte(&facture),
        "le spécimen, filigrane retiré, doit être la facture"
    );
}

/// AC7 (b) — géométrie, ordre et couleur du filigrane.
#[test]
fn le_filigrane_est_dans_la_partie_haute_gris_et_encadre() {
    let (data, invoice) = donnees();
    let i18n = i18n_avec("MUSTER");
    let ops = operations(
        &generate_specimen_qr_bill_pdf_with_date(&data, &invoice, &i18n, date_figee())
            .expect("spécimen"),
    );
    let bloc = bloc_du_filigrane(&ops, "MUSTER").expect("filigrane présent");
    let tm = bloc.tm.expect("position par Tm");
    assert!(!bloc.td, "aucun Td dans le bloc du filigrane");
    assert!(
        bloc.ordonnee_mm().unwrap() > SEP_Y_MM,
        "origine au-dessus du séparateur : {:?} mm",
        bloc.ordonnee_mm()
    );
    // Rotation non nulle et montante : b = sin(angle) > 0, et a = cos(angle) > 0.
    assert!(tm[1] > 0.0 && tm[0] > 0.0, "rotation montante : {tm:?}");
    // Le bloc précède le premier texte du contenu : aucun Tj avant lui.
    assert_eq!(
        premier_tj_hors(&ops, &(bloc.bt..=bloc.et)),
        ops.iter()
            .enumerate()
            .skip(bloc.et + 1)
            .find(|(_, op)| op.operator == "Tj")
            .map(|(i, _)| i),
        "le filigrane se dessine avant le contenu"
    );
    // Le premier texte du contenu, celui qui suit le bloc du filigrane.
    let premier = ops
        .iter()
        .enumerate()
        .skip(bloc.et + 1)
        .find(|(_, op)| op.operator == "Tj")
        .map(|(i, _)| i)
        .expect("contenu");
    // Encadré par q … Q, le gris posé DANS l'encadrement.
    assert!(
        bloc.q.is_some() && bloc.fin_q.is_some(),
        "filigrane encadré par q … Q"
    );
    assert!(
        bloc.couleur_dans_l_encadrement,
        "gris posé dans l'encadrement"
    );
    // La couleur au premier texte du contenu, pile q/Q rejouée, est celle d'avant le
    // filigrane — non le gris.
    assert_eq!(
        couleur_de_remplissage_avant(&ops, premier),
        couleur_de_remplissage_avant(&ops, bloc.bt.min(bloc.q.unwrap_or(bloc.bt))),
        "le texte de la facture n'hérite pas du gris"
    );
    // L'encadrement ne contient que le libellé du filigrane.
    let tj_encadres = ops[bloc.etendue()]
        .iter()
        .filter(|op| op.operator == "Tj")
        .count();
    assert_eq!(
        tj_encadres, 1,
        "l'encadrement q … Q ne porte que le filigrane"
    );
    // Et aucun autre Tj du libellé dans la section de paiement.
    let dans_le_paiement =
        ops.iter().enumerate().skip(bloc.et + 1).any(|(_, op)| {
            op.operator == "Tj" && kesh_qrbill::empreinte::texte_du_tj(op) == "MUSTER"
        });
    assert!(!dans_le_paiement, "le libellé ne figure qu'une fois");
}

/// La clé `invoice-pdf-specimen` suit les onze clés de la Story 85-6, elles-mêmes posées
/// après `invoice-pdf-rounding`, dans `I18N_KEYS`, et son repli est « SPECIMEN »
/// (appariement positionnel avec `DEFAULT_EN`). fix-1374 (#1374) a ajouté après elle, en
/// fin, les trois clés de la pagination : leurs replis sont vérifiés aussi, et la dernière
/// clé est la dernière d'entre elles. *(Reprise de main v0.27.0 dans l'Epic 85 : `main`
/// posait la clé juste après `invoice-pdf-rounding` ; les clés de la 85-6 s'intercalent.)*
#[test]
fn la_cle_du_specimen_est_appariee_a_son_repli() {
    let rang = |cle: &str| I18N_KEYS.iter().position(|k| *k == cle);
    assert_eq!(
        rang("invoice-pdf-net"),
        rang("invoice-pdf-rounding").map(|r| r + 1)
    );
    assert_eq!(
        rang("invoice-pdf-specimen"),
        rang("invoice-pdf-mention-excluded").map(|r| r + 1)
    );
    assert_eq!(I18N_KEYS.last(), Some(&"invoice-pdf-brought-forward"));
    let sans_catalogue = QrBillI18n::new(HashMap::new());
    assert_eq!(sans_catalogue.get("invoice-pdf-specimen"), "SPECIMEN");
    // Le voisin d'avant garde le sien : aucun décalage.
    assert_eq!(sans_catalogue.get("invoice-pdf-rounding"), "Rounding");
    assert_eq!(sans_catalogue.get("invoice-pdf-net"), "Net");
    assert_eq!(
        sans_catalogue.get("invoice-pdf-mention-excluded"),
        "Supply excluded from the scope of VAT (art. 21 VAT Act)"
    );
    // Ni ceux d'après.
    assert_eq!(sans_catalogue.get("invoice-pdf-page"), "Page");
    assert_eq!(
        sans_catalogue.get("invoice-pdf-carried-forward"),
        "Carried forward"
    );
    assert_eq!(
        sans_catalogue.get("invoice-pdf-brought-forward"),
        "Brought forward"
    );
}
