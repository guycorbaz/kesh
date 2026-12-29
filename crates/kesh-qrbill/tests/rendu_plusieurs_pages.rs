//! fix-1374 (#1374) — les factures, les rappels et les avoirs sur plusieurs pages (AC-2 à
//! AC-10). **L'oracle est le PDF produit** : les textes extraits page par page
//! (`empreinte::textes_par_page`), avec leurs ordonnées, non le plan de pagination comparé à
//! lui-même. Les libellés sont ceux du repli anglais (`QrBillI18n::default()`). Données
//! inventées.

use chrono::NaiveDate;
use kesh_qrbill::empreinte::{nombre_de_pages, operations_par_page, textes_par_page};
use kesh_qrbill::fixtures::{EN_TETES_ANGLAIS, montants_ramenes_a_gauche, pied_du_recapitulatif};
use kesh_qrbill::pdf::format_ch;
use kesh_qrbill::{
    Address, AddressType, Currency, InvoiceLinePdf, InvoicePdfData, LinePdfKind, QrBillData,
    QrBillI18n, Reference, ReminderPdf, generate_credit_note_pdf_with_date,
    generate_qr_bill_pdf_with_date, validation::build_qrr,
};
use printpdf::OffsetDateTime;
use rust_decimal::{Decimal, RoundingStrategy};
use rust_decimal_macros::dec;

type Texte = (f32, f32, String);

const COL_DESC: f32 = 20.0;
const COL_QTY: f32 = 110.0;
const COL_UNIT: f32 = 130.0;
const COL_VAT: f32 = 160.0;
const COL_TOT: f32 = 180.0;
/// Le séparateur de la section de paiement (SIX), et la marge basse d'une page sans section.
const SEP_Y: f32 = 105.0;
const MARGE_BASSE: f32 = 15.0;
/// Le plancher des rangées d'une page suivie d'une page de lignes (D4).
const PLANCHER_INTERMEDIAIRE: f32 = 27.0;

/// Reprise de main (v0.27.0) dans l'Epic 85 — une ligne de TVA du récapitulatif, telle que ces
/// tests l'écrivaient avant que la pièce ne porte son pied (`InvoicePdfData::pied`, Story 85-6).
struct InvoiceVatLinePdf {
    rate_percent: Decimal,
    amount: Decimal,
}
fn date_figee() -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(1_767_225_600).expect("timestamp valide")
}

fn proche(a: f32, b: f32) -> bool {
    (a - b).abs() < 0.01
}

fn ligne(description: &str, total: Decimal, taux: Decimal) -> InvoiceLinePdf {
    InvoiceLinePdf {
        kind: LinePdfKind::Priced,
        description: description.into(),
        quantity: dec!(1),
        unit_price: total,
        vat_rate: taux,
        line_total: total,
    }
}

fn commentaire(description: &str) -> InvoiceLinePdf {
    InvoiceLinePdf {
        kind: LinePdfKind::Comment,
        description: description.into(),
        quantity: Decimal::ZERO,
        unit_price: Decimal::ZERO,
        vat_rate: Decimal::ZERO,
        line_total: Decimal::ZERO,
    }
}

/// `n` lignes chiffrées « Prestation 001 »…, de montant `10 + i`, au taux donné.
fn prestations(n: usize, taux: Decimal) -> Vec<InvoiceLinePdf> {
    (1..=n)
        .map(|i| {
            ligne(
                &format!("Prestation {i:03}"),
                Decimal::from(10 + i as i64),
                taux,
            )
        })
        .collect()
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

/// Une facture inventée : sous-total exact, TVA par taux arrondie au centime, total.
fn facture(lignes: Vec<InvoiceLinePdf>) -> (QrBillData, InvoicePdfData) {
    let sous_total: Decimal = lignes.iter().map(|l| l.line_total).sum();
    let mut vat_lines: Vec<InvoiceVatLinePdf> = Vec::new();
    for l in lignes.iter().filter(|l| l.vat_rate > Decimal::ZERO) {
        let tva = (l.line_total * l.vat_rate / dec!(100)).round_dp(2);
        match vat_lines.iter_mut().find(|v| v.rate_percent == l.vat_rate) {
            Some(v) => v.amount += tva,
            None => vat_lines.push(InvoiceVatLinePdf {
                rate_percent: l.vat_rate,
                amount: tva,
            }),
        }
    }
    let total = sous_total + vat_lines.iter().map(|v| v.amount).sum::<Decimal>();
    let data = QrBillData {
        creditor_iban: "CH4431999123000889012".into(),
        creditor: adresse("Atelier Exemple Sàrl"),
        ultimate_debtor: Some(adresse("Client Fictif SA")),
        amount: Some(total.round_dp(2)),
        currency: Currency::Chf,
        reference: Reference::Qrr(build_qrr(7, 1374).expect("QRR")),
        unstructured_message: Some("Facture F-1374-0100".into()),
        billing_information: None,
    };
    let invoice = InvoicePdfData {
        invoice_number: "F-1374-0100".into(),
        invoice_date: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
        due_date: NaiveDate::from_ymd_opt(2026, 12, 31),
        payment_terms: Some("30 jours net".into()),
        creditor_name: "Atelier Exemple Sàrl".into(),
        creditor_address_lines: vec!["Rue des Essais 12".into(), "1000 Lausanne".into()],
        creditor_ide: Some("CHE-999.888.777 TVA".into()),
        creditor_phone: None,
        creditor_email: None,
        creditor_website: None,
        debtor_name: "Client Fictif SA".into(),
        debtor_address_lines: vec!["Chemin du Modèle 3".into(), "1200 Genève".into()],
        debtor_client_number: None,
        lines: lignes,
        pied: pied_du_recapitulatif(
            sous_total,
            vat_lines.iter().map(|v| (v.rate_percent, v.amount)),
            Decimal::ZERO,
            total,
        ),
        mentions: Vec::new(),
        creditor_vat_number: None,
        debtor_vat_number: None,
        supply_country: None,
        currency: Currency::Chf,
        origin_reference: None,
        reminder: None,
    };
    (data, invoice)
}

fn rendre(data: &QrBillData, inv: &InvoicePdfData) -> Vec<u8> {
    generate_qr_bill_pdf_with_date(data, inv, &QrBillI18n::default(), date_figee())
        .expect("rendu de la facture")
}

fn i18n_avoir() -> QrBillI18n {
    let mut i18n = QrBillI18n::default();
    i18n.entries.insert("invoice-pdf-title", "Avoir".into());
    i18n
}

fn rendre_avoir(inv: &InvoicePdfData) -> Vec<u8> {
    generate_credit_note_pdf_with_date(inv, &i18n_avoir(), date_figee()).expect("rendu de l'avoir")
}

fn textes(page: &[Texte]) -> Vec<&str> {
    page.iter().map(|(_, _, t)| t.as_str()).collect()
}

fn contient(page: &[Texte], texte: &str) -> bool {
    page.iter().any(|(_, _, t)| t == texte)
}

fn chf(montant: Decimal) -> String {
    format_ch(
        montant.round_dp_with_strategy(2, RoundingStrategy::MidpointAwayFromZero),
        2,
    )
}

/// Story 120-6b — les textes page par page, montants ramenés à l'abscisse de leur colonne
/// d'avant l'alignement à droite : pour les seuls tests qui lisent une colonne chiffrée par
/// son abscisse (sans cela, « rien à une colonne chiffrée » serait vrai à vide).
fn pages_ramenees(pdf: &[u8]) -> Vec<Vec<Texte>> {
    textes_par_page(&montants_ramenes_a_gauche(pdf, EN_TETES_ANGLAIS))
}

/// Le texte de la colonne `x` à l'ordonnée `y` de la page.
fn a(page: &[Texte], x: f32, y: f32) -> Option<String> {
    page.iter()
        .find(|(tx, ty, _)| proche(*tx, x) && proche(*ty, y))
        .map(|(_, _, t)| t.clone())
}

/// Les textes de la section de paiement d'une page (sous le séparateur, hors colonnes du
/// tableau).
fn section(page: &[Texte]) -> Vec<Texte> {
    page.iter()
        .filter(|(x, y, _)| {
            *y < SEP_Y
                && ![COL_DESC, COL_QTY, COL_UNIT, COL_VAT, COL_TOT]
                    .iter()
                    .any(|c| proche(*x, *c))
        })
        .cloned()
        .collect()
}

/// L'en-tête court d'une page de suite (D6) : le titre, le numéro et les deux noms, au-dessus
/// du séparateur. La section de paiement répète les deux noms (« Payable à », « Payable par ») :
/// seuls ceux d'au-dessus de `SEP_Y` prouvent l'en-tête. Vaut pour une page sans tableau
/// (cas (B) et (C)), qui doit s'identifier d'elle-même.
fn verifier_en_tete_court(page: &[Texte], numero_de_page: usize, titre: &str) {
    for t in [
        titre,
        "Invoice number: F-1374-0100",
        "Atelier Exemple Sàrl",
        "Client Fictif SA",
    ] {
        assert!(
            page.iter().any(|(_, y, x)| x == t && *y > SEP_Y),
            "page {numero_de_page} : « {t} » absent de l'en-tête court : {:?}",
            textes(page)
        );
    }
}

/// AC-4 et D4, sur chaque page d'un PDF : aucune page sauf la dernière ne porte de texte sous
/// 15 mm ; sur une page qui reporte son sous-total, aucune rangée (hors pied « À reporter »)
/// sous 27 mm ; la section de paiement (« Payment part », « Receipt ») est sur la seule dernière
/// page, si `avec_section` ; sur la dernière, aucun texte du tableau ni du bloc de fin sous
/// le séparateur.
fn verifier_les_planchers(pdf: &[u8], avec_section: bool) {
    let pages = pages_ramenees(pdf);
    let n = pages.len();
    for (i, page) in pages.iter().enumerate() {
        let derniere = i + 1 == n;
        if !derniere {
            for (x, y, t) in page {
                assert!(
                    *y >= MARGE_BASSE,
                    "page {} : « {t} » à ({x}, {y}) sous 15 mm",
                    i + 1
                );
            }
            let pied = page
                .iter()
                .find(|(_, _, t)| t == "Carried forward")
                .map(|(_, y, _)| *y);
            // Une page sans pied (cas (B) : elle porte le bloc de fin, la section suit seule)
            // n'a que la marge de 15 mm.
            for (x, y, t) in page.iter().filter(|_| pied.is_some()) {
                if Some(*y) != pied {
                    assert!(
                        *y >= PLANCHER_INTERMEDIAIRE,
                        "page {} : « {t} » à ({x}, {y}) sous le plancher intermédiaire",
                        i + 1
                    );
                }
            }
            assert!(
                !contient(page, "Payment part"),
                "section sur la page {}",
                i + 1
            );
            assert!(
                !contient(page, "Receipt"),
                "récépissé sur la page {}",
                i + 1
            );
        } else if !avec_section {
            // Un avoir n'a pas de section : rien ne descend sous la marge de 15 mm.
            for (x, y, t) in page {
                assert!(
                    *y >= MARGE_BASSE,
                    "dernière page : « {t} » à ({x}, {y}) sous 15 mm"
                );
            }
        } else {
            assert!(
                contient(page, "Payment part"),
                "section absente de la dernière page"
            );
            assert!(contient(page, "Receipt"));
            for (x, y, t) in page {
                if *y < SEP_Y {
                    assert!(
                        ![COL_DESC, COL_QTY, COL_UNIT, COL_VAT, COL_TOT]
                            .iter()
                            .any(|c| proche(*x, *c)),
                        "dernière page : « {t} » du tableau à ({x}, {y}), sous le séparateur"
                    );
                }
            }
        }
    }
    // Les ciseaux (courbes de Bézier, SIX § 3.7) ne sont que sur la dernière page.
    let ops = operations_par_page(pdf);
    for (i, page) in ops.iter().enumerate() {
        let courbes = page.iter().filter(|o| o.operator == "c").count();
        if i + 1 == n && avec_section {
            assert!(courbes > 0, "ciseaux absents de la dernière page");
        } else {
            assert_eq!(courbes, 0, "ciseaux sur la page {}", i + 1);
        }
    }
}

/// « Page n / N » en haut à droite de chaque page : 8 pt, au-dessus de 281 mm, à gauche de
/// 190 mm.
fn verifier_les_numeros(pdf: &[u8]) {
    let pages = textes_par_page(pdf);
    let n = pages.len();
    for (i, page) in pages.iter().enumerate() {
        let attendu = format!("Page {} / {n}", i + 1);
        let (x, y, _) = page
            .iter()
            .find(|(_, _, t)| *t == attendu)
            .unwrap_or_else(|| panic!("« {attendu} » absent : {:?}", textes(page)));
        assert!(
            *y > 281.0 && *x < 190.0 && *x > 150.0,
            "« {attendu} » à ({x}, {y})"
        );
        assert_eq!(
            page.iter()
                .filter(|(_, _, t)| t.starts_with("Page "))
                .count(),
            1,
            "un seul numéro sur la page {}",
            i + 1
        );
    }
}

/// AC-2 — trois pages : toutes les désignations, dans l'ordre, chacune une fois ; le montant de
/// chaque ligne sur la page et à l'ordonnée de sa désignation ; « Page n / 3 ».
#[test]
fn ac2_facture_de_trois_pages() {
    let (data, inv) = facture(prestations(80, Decimal::ZERO));
    let pdf = rendre(&data, &inv);
    assert_eq!(nombre_de_pages(&pdf), 3);
    let pages = pages_ramenees(&pdf);
    let mut lues = Vec::new();
    for page in &pages {
        for (x, y, t) in page {
            if let Some(rang) = t.strip_prefix("Prestation ") {
                assert!(proche(*x, COL_DESC));
                let i: usize = rang.parse().unwrap();
                assert_eq!(
                    a(page, COL_TOT, *y),
                    Some(chf(Decimal::from(10 + i as i64))),
                    "montant de {t}"
                );
                lues.push(t.clone());
            }
        }
    }
    let attendues: Vec<String> = (1..=80).map(|i| format!("Prestation {i:03}")).collect();
    assert_eq!(lues, attendues);
    verifier_les_numeros(&pdf);
    verifier_les_planchers(&pdf, true);
}

/// AC-3 — un commentaire de cinq rangées qui ne tient pas au pied de la page 1 passe entier en
/// page 2, ses cinq lignes consécutives.
#[test]
fn ac3_commentaire_insecable() {
    let mut lignes = prestations(24, Decimal::ZERO); // 159 à 44
    lignes.push(commentaire("Un\nDeux\nTrois\nQuatre\nCinq")); // 39, 34, 29, 24 : ne tient pas
    lignes.extend(prestations(2, Decimal::ZERO));
    let (data, inv) = facture(lignes);
    let pdf = rendre(&data, &inv);
    let pages = textes_par_page(&pdf);
    assert!(!contient(&pages[0], "Un"));
    let ys: Vec<f32> = ["Un", "Deux", "Trois", "Quatre", "Cinq"]
        .iter()
        .map(|t| {
            pages[1]
                .iter()
                .find(|(_, _, x)| x == t)
                .unwrap_or_else(|| panic!("« {t} » absent de la page 2"))
                .1
        })
        .collect();
    for paire in ys.windows(2) {
        assert!(proche(paire[0] - paire[1], 5.0), "{ys:?}");
    }
    verifier_les_planchers(&pdf, true);
}

/// AC-5 — cas (B) : douze lignes tiennent avec le bloc de fin en page 1, la section de
/// paiement part seule en page 2, sous l'en-tête court, identique à celle d'une facture
/// d'une page au même montant.
#[test]
fn ac5_section_de_paiement_seule() {
    let (data, inv) = facture(prestations(12, Decimal::ZERO));
    let pdf = rendre(&data, &inv);
    assert_eq!(nombre_de_pages(&pdf), 2);
    let pages = pages_ramenees(&pdf);
    // Story 85-11 (C-6-23) : sans taux positif, le total s'intitule « Total ».
    assert!(contient(&pages[0], "Total"));
    assert!(
        !contient(&pages[0], "Carried forward"),
        "pas de report vers une page sans ligne"
    );
    assert!(!contient(&pages[1], "Brought forward"));
    assert!(
        !contient(&pages[1], "Description"),
        "pas d'en-têtes de colonnes"
    );
    verifier_en_tete_court(&pages[1], 2, "Invoice");
    // La même section qu'une facture d'une page au même montant.
    let mut une_page = inv.clone();
    une_page.lines = vec![ligne("Forfait", inv.pied.total, Decimal::ZERO)];
    let reference = pages_ramenees(&rendre(&data, &une_page));
    assert_eq!(section(&pages[1]), section(&reference[0]));
    verifier_les_numeros(&pdf);
    verifier_les_planchers(&pdf, true);
}

/// AC-6 — cas (C), au pire bloc de fin (trois taux, arrondi, rappel avec règlement partiel et
/// frais) : 27 lignes remplissent la page 1, le bloc de fin et la section tiennent sur la
/// page 2.
#[test]
fn ac6_bloc_de_fin_seul_au_pire_cas() {
    let lignes: Vec<InvoiceLinePdf> = (1..=27)
        .map(|i| {
            let taux = [dec!(8.10), dec!(2.60), dec!(3.80)][i % 3];
            ligne(&format!("Prestation {i:03}"), dec!(33.31), taux)
        })
        .collect();
    let (mut data, mut inv) = facture(lignes);
    let arrondi = (inv.pied.total * dec!(20)).round() / dec!(20) - inv.pied.total;
    assert!(!arrondi.is_zero());
    inv.pied.arrondi = arrondi;
    inv.pied.total += arrondi;
    inv.reminder = Some(ReminderPdf {
        amount_settled: dec!(100.00),
        amount_due: inv.pied.total - dec!(100.00),
        fees: dec!(20.00),
    });
    data.amount = Some(inv.pied.total - dec!(80.00));
    let pdf = rendre(&data, &inv);
    assert_eq!(nombre_de_pages(&pdf), 2);
    let pages = textes_par_page(&pdf);
    assert!(contient(&pages[0], "Prestation 027"));
    assert!(!contient(&pages[0], "Total (incl. VAT)"));
    // Story 85-11 : le pied complet (« Net » au lieu de « Subtotal », « Gross » ajouté).
    for t in [
        "Net",
        "Gross",
        "Rounding",
        "Total (incl. VAT)",
        "Already paid",
        "Amount due",
        "Reminder fees",
    ] {
        let (_, y, _) = pages[1]
            .iter()
            .find(|(_, _, x)| x == t)
            .unwrap_or_else(|| panic!("« {t} » absent de la page 2"));
        assert!(*y > SEP_Y, "« {t} » à {y}, sur la section");
    }
    assert!(!contient(&pages[1], "Description"));
    verifier_en_tete_court(&pages[1], 2, "Reminder");
    verifier_les_numeros(&pdf);
    verifier_les_planchers(&pdf, true);
}

/// AC-7 — le report : « Carried forward » au pied de chaque page suivie d'une page de lignes,
/// « Brought forward » en tête de la suivante, même somme ; le dernier report plus les lignes
/// de la dernière page égale le sous-total, sur les valeurs exactes. Des montants à trois
/// décimales (10,005) distinguent la somme exacte de l'addition des chiffres imprimés ; le
/// taux de 8,1 % montre que le report ne compte pas la TVA (mutation M9).
#[test]
fn ac7_report_du_sous_total() {
    let lignes: Vec<InvoiceLinePdf> = (1..=80)
        .map(|i| ligne(&format!("Prestation {i:03}"), dec!(10.005), dec!(8.10)))
        .collect();
    let (data, inv) = facture(lignes.clone());
    let pdf = rendre(&data, &inv);
    let pages = pages_ramenees(&pdf);
    assert_eq!(pages.len(), 3);
    let mut cumul = Decimal::ZERO;
    let mut deja = 0;
    for (i, page) in pages.iter().enumerate() {
        let posees = page
            .iter()
            .filter(|(_, _, t)| t.starts_with("Prestation "))
            .count();
        if i > 0 {
            let (_, y, _) = page
                .iter()
                .find(|(_, _, t)| t == "Brought forward")
                .expect("Report");
            assert!(proche(*y, 249.0), "« Brought forward » à {y}");
            assert_eq!(a(page, COL_TOT, *y), Some(chf(cumul)));
        }
        cumul += lignes[deja..deja + posees]
            .iter()
            .map(|l| l.line_total)
            .sum::<Decimal>();
        deja += posees;
        if i + 1 < pages.len() {
            let (x, y, _) = page
                .iter()
                .find(|(_, _, t)| t == "Carried forward")
                .expect("À reporter");
            assert!(proche(*x, COL_UNIT));
            assert_eq!(a(page, COL_TOT, *y), Some(chf(cumul)));
        } else {
            assert!(!contient(page, "Carried forward"));
        }
    }
    assert_eq!(deja, 80);
    assert_eq!(
        cumul, inv.pied.net,
        "dernier report + dernière page = sous-total"
    );
    assert_eq!(
        chf(cumul),
        "800.40",
        "somme exacte, non l'addition des 10.01 imprimés"
    );
}

/// AC-7, D5 — le premier bloc trop haut pour la page 1 la laisse vide de rangées, avec
/// « Carried forward 0.00 » à son pied ; une ligne négative (avoir) se reporte avec son signe.
#[test]
fn ac7_report_a_zero_et_negatif() {
    let texte: String = (1..=30).map(|i| format!("Paragraphe {i}\n")).collect();
    let (data, inv) = facture(vec![
        commentaire(&texte),
        ligne("Remise", dec!(-12.50), Decimal::ZERO),
        // Une facture se paie : son total reste positif (la section QR le refuse sinon).
        ligne("Prestation finale", dec!(50.00), Decimal::ZERO),
    ]);
    let pdf = rendre(&data, &inv);
    let pages = pages_ramenees(&pdf);
    let (_, y, _) = pages[0]
        .iter()
        .find(|(_, _, t)| t == "Carried forward")
        .expect("À reporter");
    assert_eq!(a(&pages[0], COL_TOT, *y), Some("0.00".into()));
    assert!(contient(&pages[1], "Paragraphe 30"));

    let mut lignes = prestations(26, Decimal::ZERO);
    lignes.push(ligne("Remise", dec!(-1000.00), Decimal::ZERO));
    lignes.extend(prestations(3, Decimal::ZERO));
    let (_, mut avoir) = facture(lignes);
    avoir.payment_terms = None;
    let pdf = rendre_avoir(&avoir);
    let pages = pages_ramenees(&pdf);
    let somme: Decimal = (1..=26).map(|i| Decimal::from(10 + i)).sum::<Decimal>() - dec!(1000.00);
    let (_, y, _) = pages[0]
        .iter()
        .find(|(_, _, t)| t == "Carried forward")
        .expect("À reporter");
    assert_eq!(a(&pages[0], COL_TOT, *y), Some(chf(somme)));
    assert!(somme < Decimal::ZERO);
}

/// AC-8 — l'en-tête court des pages 2 à N : émetteur, titre, numéro, destinataire, en-têtes de
/// colonnes ; ni adresse, ni IDE, ni date.
#[test]
fn ac8_en_tete_court() {
    let (data, inv) = facture(prestations(80, Decimal::ZERO));
    let pdf = rendre(&data, &inv);
    let pages = textes_par_page(&pdf);
    for (i, page) in pages.iter().enumerate().skip(1) {
        for t in [
            "Atelier Exemple Sàrl",
            "Invoice",
            "Invoice number: F-1374-0100",
            "Client Fictif SA",
            "Description",
            "Total",
        ] {
            assert!(
                contient(page, t),
                "page {} : « {t} » absent : {:?}",
                i + 1,
                textes(page)
            );
        }
        // La section de paiement de la dernière page porte l'adresse : elle est hors de l'en-tête.
        let derniere = i + 1 == pages.len();
        for (_, _, t) in page.iter().filter(|(_, y, _)| !derniere || *y >= SEP_Y) {
            assert!(
                !t.contains("Rue des Essais") && !t.contains("CHE-") && !t.starts_with("Date"),
                "page {} : « {t} » répété",
                i + 1
            );
        }
    }
}

/// AC-9 — le rappel d'une facture de deux pages : titre « Reminder » sur chaque page, bloc de
/// rappel sous le total, sur la page du bloc de fin ; et le rappel d'une facture qui remplit
/// juste sa page, refusé avant la story, se rend.
#[test]
fn ac9_rappel() {
    let (mut data, mut inv) = facture(prestations(40, dec!(8.10)));
    inv.reminder = Some(ReminderPdf {
        amount_settled: dec!(50.00),
        amount_due: inv.pied.total - dec!(50.00),
        fees: dec!(20.00),
    });
    data.amount = Some((inv.pied.total - dec!(30.00)).round_dp(2));
    let pdf = rendre(&data, &inv);
    let pages = textes_par_page(&pdf);
    assert!(pages.len() >= 2);
    for page in &pages {
        assert!(contient(page, "Reminder"), "{:?}", textes(page));
    }
    let fin = pages
        .iter()
        .position(|p| contient(p, "Total (incl. VAT)"))
        .expect("total");
    let y_total = pages[fin]
        .iter()
        .find(|(_, _, t)| t == "Total (incl. VAT)")
        .unwrap()
        .1;
    for t in ["Already paid", "Amount due", "Reminder fees"] {
        let y = pages[fin].iter().find(|(_, _, x)| x == t).expect(t).1;
        assert!(y < y_total, "« {t} » sous le total");
    }
    verifier_les_planchers(&pdf, true);

    // Huit lignes sans TVA remplissent la page ; leur rappel (quatre lignes de bloc) se rend.
    let (mut data, mut inv) = facture(prestations(8, Decimal::ZERO));
    inv.reminder = Some(ReminderPdf {
        amount_settled: dec!(10.00),
        amount_due: inv.pied.total - dec!(10.00),
        fees: dec!(20.00),
    });
    data.amount = Some(inv.pied.total + dec!(10.00));
    let pdf = rendre(&data, &inv);
    assert!(nombre_de_pages(&pdf) >= 2);
    verifier_les_planchers(&pdf, true);
}

/// AC-10 — un avoir de 60 lignes : plusieurs pages, aucune section de paiement, total sur la
/// dernière.
#[test]
fn ac10_avoir_de_plusieurs_pages() {
    let (_, mut inv) = facture(prestations(60, dec!(8.10)));
    inv.payment_terms = None;
    inv.origin_reference = Some("F-1374-0099".into());
    let pdf = rendre_avoir(&inv);
    let pages = textes_par_page(&pdf);
    assert!(pages.len() >= 2);
    for page in &pages {
        assert!(!contient(page, "Payment part") && !contient(page, "Receipt"));
        assert!(contient(page, "Avoir"));
    }
    assert!(contient(pages.last().unwrap(), "Total (incl. VAT)"));
    verifier_les_numeros(&pdf);
    verifier_les_planchers(&pdf, false);
}

/// AC-1 — une facture d'une page n'a ni numéro de page ni report.
#[test]
fn ac1_une_page_sans_numero_ni_report() {
    let (data, inv) = facture(prestations(8, Decimal::ZERO));
    let pdf = rendre(&data, &inv);
    assert_eq!(nombre_de_pages(&pdf), 1);
    let page = &textes_par_page(&pdf)[0];
    assert!(!page.iter().any(|(_, _, t)| t.starts_with("Page ")));
    assert!(!contient(page, "Carried forward") && !contient(page, "Brought forward"));
}

/// Aucun texte sous 15 mm hors section, sur une famille de pièces engendrées (D4, AC-4).
#[test]
fn famille_de_pieces_planchers_tenus() {
    for n in [9, 20, 25, 26, 27, 28, 50, 71, 72, 120] {
        for taux in [Decimal::ZERO, dec!(8.10)] {
            let (data, inv) = facture(prestations(n, taux));
            let pdf = rendre(&data, &inv);
            verifier_les_planchers(&pdf, true);
            verifier_les_numeros(&pdf);
            let (_, mut avoir) = facture(prestations(n, taux));
            avoir.payment_terms = None;
            verifier_les_planchers(&rendre_avoir(&avoir), false);
        }
    }
}

// ---------------------------------------------------------------------------------------
// 106-2 (#1363) — la désignation d'une ligne chiffrée se coupe sur plusieurs rangées au lieu
// d'être tronquée à 44 caractères. Largeur de la désignation : 87 mm (9 pt).
// ---------------------------------------------------------------------------------------

/// Largeur maximale d'une rangée de désignation, en mm (`COL_QTY - COL_DESC - 3`).
const DESIGNATION_LARGEUR: f32 = 87.0;

/// Des mots ordinaires, sur `n` caractères au moins (coupés au mot entier).
fn mots(n: usize) -> String {
    let base = [
        "Entretien",
        "annuel",
        "de",
        "la",
        "chaudière",
        "et",
        "des",
        "radiateurs",
        "du",
        "bâtiment",
        "principal",
        "avec",
        "contrôle",
    ];
    let mut texte = String::new();
    let mut i = 0;
    while texte.chars().count() < n {
        if !texte.is_empty() {
            texte.push(' ');
        }
        texte.push_str(base[i % base.len()]);
        i += 1;
    }
    texte
}

/// Les rangées de désignation d'une page d'une facture d'une seule page : textes à `COL_DESC`
/// entre l'en-tête de colonnes (« Description ») et le total, de haut en bas. Story 85-11
/// (C-6-9, C-6-23) : le total est à `COL_QTY` quand le pied est imprimé, à `COL_UNIT` sinon,
/// intitulé « Total (incl. VAT) » ou « Total » (les libellés admis de `fixtures.rs`).
fn rangees_de_designation(page: &[Texte]) -> Vec<(f32, String)> {
    let haut = page
        .iter()
        .find(|(x, _, t)| proche(*x, COL_DESC) && t == "Description")
        .expect("en-tête de colonne")
        .1;
    let bas = page
        .iter()
        .find(|(x, _, t)| {
            (proche(*x, COL_UNIT) || proche(*x, COL_QTY))
                && kesh_qrbill::fixtures::LIBELLES_ANGLAIS
                    .total
                    .contains(&t.as_str())
        })
        .expect("total")
        .1;
    let mut rangees: Vec<(f32, String)> = page
        .iter()
        .filter(|(x, y, _)| proche(*x, COL_DESC) && *y < haut - 0.01 && *y > bas + 0.01)
        .map(|(_, y, t)| (*y, t.clone()))
        .collect();
    rangees.sort_by(|a, b| b.0.total_cmp(&a.0));
    rangees
}

/// Facture d'une ligne chiffrée de désignation donnée, rendue.
fn rendu_d_une_designation(description: &str) -> Vec<u8> {
    let (data, inv) = facture(vec![ligne(description, dec!(10), Decimal::ZERO)]);
    rendre(&data, &inv)
}

/// AC-1 — une désignation de 80 et de 200 caractères s'imprime **entière**, coupée entre deux
/// mots, chaque rangée d'au plus 87 mm ; aucun « … » ; rangées jointes, elle redonne la
/// désignation.
#[test]
fn designation_de_80_et_200_caracteres_entiere() {
    for (n, minimum) in [(80, 2), (200, 4)] {
        let description = mots(n);
        let pdf = rendu_d_une_designation(&description);
        let pages = textes_par_page(&pdf);
        assert_eq!(pages.len(), 1);
        let rangees = rangees_de_designation(&pages[0]);
        assert!(
            rangees.len() >= minimum,
            "{n} caractères : {} rangées",
            rangees.len()
        );
        for (_, t) in &rangees {
            assert!(
                kesh_qrbill::largeur_mm(t, 9.0, false) <= DESIGNATION_LARGEUR,
                "rangée trop large : {t:?}"
            );
            assert!(!t.contains('…'), "{t:?}");
        }
        let jointes: Vec<&str> = rangees.iter().map(|(_, t)| t.as_str()).collect();
        assert_eq!(jointes.join(" "), description);
    }
}

/// AC-3 — un mot de 120 caractères se coupe au dernier caractère qui tient, sans rien perdre.
#[test]
fn mot_de_120_caracteres_coupe() {
    let mot = "abcdefghij".repeat(12);
    let pdf = rendu_d_une_designation(&mot);
    let rangees = rangees_de_designation(&textes_par_page(&pdf)[0]);
    assert!(rangees.len() >= 2);
    for (_, t) in &rangees {
        assert!(kesh_qrbill::largeur_mm(t, 9.0, false) <= DESIGNATION_LARGEUR);
    }
    let concat: String = rangees.iter().map(|(_, t)| t.as_str()).collect();
    assert_eq!(concat, mot);
}

/// AC-4 — quantité, prix, TVA et total à l'ordonnée de la **première** rangée ; les rangées
/// suivantes n'ont aucun montant ; la ligne suivante commence `n` pas plus bas.
#[test]
fn montants_sur_la_premiere_rangee() {
    let description = mots(200);
    let (data, inv) = facture(vec![
        ligne(&description, dec!(10), dec!(8.10)),
        ligne("Suivante", dec!(20), dec!(8.10)),
    ]);
    let pdf = rendre(&data, &inv);
    let page = &pages_ramenees(&pdf)[0];
    let premiere = page
        .iter()
        .find(|(x, _, t)| proche(*x, COL_DESC) && t.starts_with("Entretien"))
        .expect("première rangée")
        .1;
    for (x, v) in [
        (COL_QTY, "1.00"),
        (COL_UNIT, "10.00"),
        // Story 85-11 (AC-10) : le taux par `format_vat_rate` (anglais, langue du test).
        (COL_VAT, "8.1 %"),
        (COL_TOT, "10.00"),
    ] {
        assert_eq!(a(page, x, premiere).as_deref(), Some(v), "colonne {x}");
    }
    let suivante = page
        .iter()
        .find(|(x, _, t)| proche(*x, COL_DESC) && t == "Suivante")
        .expect("ligne suivante")
        .1;
    // Rangées de la désignation : celles à COL_DESC entre la première et « Suivante ».
    let n = page
        .iter()
        .filter(|(x, y, _)| proche(*x, COL_DESC) && *y <= premiere + 0.01 && *y > suivante + 0.01)
        .count();
    assert!(n >= 4, "{n} rangées");
    assert!(proche(premiere - suivante, 5.0 * n as f32));
    // Aucun montant entre la première rangée et la ligne suivante.
    for (x, y, t) in page {
        if [COL_QTY, COL_UNIT, COL_VAT, COL_TOT]
            .iter()
            .any(|c| proche(*x, *c))
            && *y < premiere - 0.01
            && *y > suivante + 0.01
        {
            panic!("montant « {t} » sur une rangée de suite, à ({x}, {y})");
        }
    }
    assert_eq!(a(page, COL_TOT, suivante).as_deref(), Some("20.00"));
}

/// AC-5 — une désignation de plusieurs rangées qui ne tient plus au pied de la page 1 passe
/// **entière** en page 2 : « À reporter » en bas de la page 1, « Report » en haut de la 2,
/// aucun texte sous le plancher.
#[test]
fn designation_insecable_au_pied_de_la_page() {
    let mut lignes = prestations(24, Decimal::ZERO); // la ligne suivante part à 39 mm
    let longue = mots(450); // une dizaine de rangées : ne tient pas sous 39 mm
    lignes.push(ligne(&longue, dec!(5), Decimal::ZERO));
    lignes.extend(prestations(2, Decimal::ZERO));
    let (data, inv) = facture(lignes);
    let pdf = rendre(&data, &inv);
    let pages = textes_par_page(&pdf);
    assert!(pages.len() >= 2);
    let premiere_mot = longue.split(' ').next().unwrap();
    assert!(
        !pages[0]
            .iter()
            .any(|(x, _, t)| proche(*x, COL_DESC) && t.starts_with(premiere_mot)),
        "la désignation ne commence pas en page 1"
    );
    assert!(contient(&pages[0], "Carried forward"));
    assert!(contient(&pages[1], "Brought forward"));
    // Toutes les rangées de la désignation sont sur la page 2, à pas de 5 mm.
    let debut = pages[1]
        .iter()
        .find(|(x, _, t)| proche(*x, COL_DESC) && t.starts_with(premiere_mot))
        .expect("début de la désignation en page 2");
    let rangees: Vec<&Texte> = pages[1]
        .iter()
        .filter(|(x, y, _)| proche(*x, COL_DESC) && *y <= debut.1 + 0.01 && *y > debut.1 - 60.0)
        .collect();
    let mut ys: Vec<f32> = rangees.iter().map(|(_, y, _)| *y).collect();
    ys.sort_by(|a, b| b.total_cmp(a));
    let jointes: String = {
        let mut v: Vec<&Texte> = rangees.clone();
        v.sort_by(|a, b| b.1.total_cmp(&a.1));
        v.iter()
            .take_while(|(_, _, t)| !t.starts_with("Prestation"))
            .map(|(_, _, t)| t.as_str())
            .collect::<Vec<_>>()
            .join(" ")
    };
    assert_eq!(jointes, longue);
    verifier_les_numeros(&pdf);
    verifier_les_planchers(&pdf, true);
}

/// 106-2 (revue P1, L-1) — un bloc d'**une rangée de plus** que la place restante au pied de la
/// page 1 (24 prestations ; ordre de grandeur, non recalculé : la prochaine rangée part vers 39 mm,
/// le plancher vers 27 mm, trois rangées tiennent, la quatrième non) passe **entier** en page 2 ;
/// le test ne dépend pas de ces valeurs, il le vérifie par le dessin. Un plan qui sous-compte
/// d'une rangée (mutation M6) dessinerait la quatrième sous le plancher : seul
/// `verifier_les_planchers` le voit, car les tests de décompte ne regardent pas le dessin.
#[test]
fn designation_d_une_rangee_de_trop_ne_passe_pas_sous_le_plancher() {
    let mut lignes = prestations(24, Decimal::ZERO);
    lignes.push(ligne("Bloc\n\n\nFin", dec!(5), Decimal::ZERO)); // 4 rangées
    lignes.extend(prestations(2, Decimal::ZERO));
    let (data, inv) = facture(lignes);
    let pdf = rendre(&data, &inv);
    let pages = textes_par_page(&pdf);
    assert!(pages.len() >= 2);
    assert!(
        !pages[0]
            .iter()
            .any(|(x, _, t)| proche(*x, COL_DESC) && t == "Bloc"),
        "le bloc de quatre rangées ne commence pas en page 1"
    );
    assert!(
        pages[1]
            .iter()
            .any(|(x, _, t)| proche(*x, COL_DESC) && t == "Bloc"),
        "le bloc est entier en page 2"
    );
    verifier_les_planchers(&pdf, true);
}

/// AC-6 — le seuil se compte en rangées imprimées : 44 tient, 45 est refusée (au rendu :
/// `LigneHorsPage`).
#[test]
fn seuil_de_44_et_45_rangees() {
    let a_44 = format!("x{}x", "\n".repeat(43));
    let a_45 = format!("x{}x", "\n".repeat(44));
    let (data, inv) = facture(vec![ligne(&a_44, dec!(10), Decimal::ZERO)]);
    let pdf = rendre(&data, &inv);
    verifier_les_planchers(&pdf, true);
    assert!(nombre_de_pages(&pdf) >= 2);
    for refusee in [a_45, vec!["@".repeat(27); 35].join(" ")] {
        let (data, inv) = facture(vec![ligne(&refusee, dec!(10), Decimal::ZERO)]);
        let r = generate_qr_bill_pdf_with_date(&data, &inv, &QrBillI18n::default(), date_figee());
        assert!(
            matches!(
                r,
                Err(kesh_qrbill::QrBillError::LigneHorsPage {
                    ligne: 1,
                    place: 44,
                    ..
                })
            ),
            "{:?}",
            r.err()
        );
    }
    // Des mots très larges d'un seul tenant (1000 `W`, 1000 `@`) tiennent.
    for large in ["W".repeat(1000), "@".repeat(1000)] {
        let (data, inv) = facture(vec![ligne(&large, dec!(10), Decimal::ZERO)]);
        let pdf = rendre(&data, &inv);
        verifier_les_planchers(&pdf, true);
    }
}

/// AC-8 — une désignation sans rien d'imprimable compte une rangée : ses montants s'impriment.
#[test]
fn designation_sans_rien_d_imprimable() {
    let (data, inv) = facture(vec![ligne("\u{200B}", dec!(10), Decimal::ZERO)]);
    let pdf = rendre(&data, &inv);
    let page = &pages_ramenees(&pdf)[0];
    assert!(
        page.iter()
            .any(|(x, _, t)| proche(*x, COL_TOT) && t == "10.00"),
        "{:?}",
        textes(page)
    );
}

/// AC-7 — l'avoir imprime lui aussi la désignation entière, montants sur la première rangée.
#[test]
fn avoir_imprime_la_designation_entiere() {
    let description = mots(200);
    let (_, mut inv) = facture(vec![ligne(&description, dec!(10), Decimal::ZERO)]);
    inv.payment_terms = None;
    inv.origin_reference = Some("F-1374-0099".into());
    let pdf = rendre_avoir(&inv);
    let pages = textes_par_page(&pdf);
    let rangees: Vec<String> = pages[0]
        .iter()
        .filter(|(x, y, _)| proche(*x, COL_DESC) && *y < 167.0 && *y > 100.0)
        .map(|(_, _, t)| t.clone())
        .collect();
    assert_eq!(rangees.join(" "), description);
    assert!(!rangees.iter().any(|t| t.contains('…')));
    verifier_les_planchers(&pdf, false);
}

/// AC-7 — le rappel imprime la désignation entière, le bloc de rappel sous la dernière rangée.
#[test]
fn rappel_imprime_la_designation_entiere() {
    let description = mots(200);
    let (mut data, mut inv) = facture(vec![ligne(&description, dec!(10), Decimal::ZERO)]);
    inv.reminder = Some(ReminderPdf {
        amount_settled: dec!(2.00),
        amount_due: inv.pied.total - dec!(2.00),
        fees: dec!(5.00),
    });
    data.amount = Some(inv.pied.total + dec!(3.00));
    let pdf = rendre(&data, &inv);
    let pages = textes_par_page(&pdf);
    let rangees: Vec<String> = pages[0]
        .iter()
        .filter(|(x, y, _)| proche(*x, COL_DESC) && *y < 167.0 && *y > 100.0)
        .filter(|(_, _, t)| !t.starts_with("Payment terms"))
        .map(|(_, _, t)| t.clone())
        .collect();
    assert!(rangees.join(" ").starts_with(&description), "{:?}", rangees);
    verifier_les_planchers(&pdf, true);
}
