//! fix-1374 (#1374), étape 0 — dix pièces d'**une page** se rendent **à l'identique** d'avant
//! la pagination (AC-1b, D1).
//!
//! `rendu_avant_apres.rs` (Story 49-1b) ne fige que des pièces faites de lignes chiffrées : ni
//! commentaire, ni titre, ni pièce à la capacité exacte avec récapitulatif, ni rappel à la
//! limite, ni conditions de paiement tassées. C'est pourtant là que la refonte du dessin en
//! plusieurs pages peut déplacer une opération sans qu'un test le voie. Les références de ce
//! fichier ont été capturées **avant tout changement de code** de la story, par
//! `KESH_REFERENCES=ecrire cargo test -p kesh-qrbill --test rendu_une_page -- --ignored capturer`,
//! puis relues par `KESH_REFERENCES=comparer` (stabilité). Elles sont dans
//! `tests/fixtures/une-page-avant-1374/`, un fichier par pièce.
//!
//! La comparaison porte sur l'**empreinte** du rendu (`kesh_qrbill::empreinte`, gelé) : condensat
//! des opérations de contenu, polices, ressources, `MediaBox`, nombre de pages, textes. Ses
//! angles morts sont ceux qu'écrit `rendu_avant_apres.rs`.
//!
//! ⛔ Les scénarios ne changent pas après la capture : un scénario modifié comparerait autre
//! chose que ce qui a été capturé. Données inventées ; aucune donnée réelle.
//!
//! **Capacités d'avant la story** (plancher d'une facture `SEP_Y + 15` = 120 mm, première
//! rangée à 159 mm, pas de 5 mm, garde `ty < plancher`) : 8 rangées sans récapitulatif, 6 avec
//! deux lignes de récapitulatif (plancher 130), 5 avec quatre (139), 4 avec cinq (143,5) ; un
//! bloc de rappel de `k` lignes réserve `4,5 × k` mm de plus. Le mode `ecrire` vérifie, pour
//! chaque pièce dite « à la capacité exacte », qu'une rangée de plus était refusée.
//!
//! **Story 85-11 (C-11-11, C-11-14).** Le pied complet, le libellé du total selon les taux et
//! les conditions à gauche du total changent le rendu de ces pièces ; certaines passent sur deux
//! pages, la section de paiement seule sur la seconde (cas (B)). `une-page-avant-1374/` n'est
//! jamais régénéré : l'écart du rendu se **classe** contre lui (`classer_les_ecarts`, C-11-8),
//! et le rendu d'aujourd'hui se compare exactement à `une-page-apres-85-11/`, capturé une fois
//! par `capturer_references_une_page_apres_85_11` (`KESH_REFERENCES=ecrire`). Les deux
//! assertions du mode d'écriture (une page, une rangée de plus refusée) ne valent que pour le
//! jeu d'avant.
//!
//! **Story 120-6b (#1423, #1399).** Les montants s'alignent à droite ; aucune référence n'est
//! recapturée. Un rendu se compare après `montants_ramenes_a_gauche`, qui défait ce seul
//! déplacement ; une capture écrit le vrai rendu.

use std::path::{Path, PathBuf};

use chrono::NaiveDate;
use kesh_qrbill::empreinte::{
    ModeReferences, ecrire_ou_comparer, empreinte, mode_references, textes_par_page,
};
use kesh_qrbill::fixtures::{
    EN_TETES_ANGLAIS, classer_les_ecarts, libelles_des_references, montants_ramenes_a_gauche,
    pied_du_recapitulatif,
};
use kesh_qrbill::{
    Address, AddressType, Currency, InvoiceLinePdf, InvoicePdfData, LinePdfKind, QrBillData,
    QrBillI18n, Reference, ReminderPdf, generate_credit_note_pdf_with_date,
    generate_qr_bill_pdf_with_date, validation::build_qrr,
};
use printpdf::OffsetDateTime;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

/// Reprise de main (v0.27.0) dans l'Epic 85 — une ligne de TVA du récapitulatif, telle que ces
/// tests l'écrivaient avant que la pièce ne porte son pied (`InvoicePdfData::pied`, Story 85-6).
struct InvoiceVatLinePdf {
    rate_percent: Decimal,
    amount: Decimal,
}
fn dossier_des_references() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/une-page-avant-1374")
}

/// Les références de la Story 85-11 (C-11-14).
fn dossier_apres_85_11() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/une-page-apres-85-11")
}

/// Date de création figée (elle n'entre pas dans l'empreinte).
fn date_figee() -> OffsetDateTime {
    OffsetDateTime::from_unix_timestamp(1_767_225_600).expect("timestamp valide")
}

/// Une ligne chiffrée.
fn ligne(description: &str, quantite: Decimal, prix: Decimal, taux: Decimal) -> InvoiceLinePdf {
    InvoiceLinePdf {
        kind: LinePdfKind::Priced,
        description: description.into(),
        quantity: quantite,
        unit_price: prix,
        vat_rate: taux,
        line_total: (quantite * prix).round_dp(2),
    }
}

/// Une ligne de texte (commentaire ou titre), sans montant.
fn texte(kind: LinePdfKind, description: &str) -> InvoiceLinePdf {
    InvoiceLinePdf {
        kind,
        description: description.into(),
        quantity: Decimal::ZERO,
        unit_price: Decimal::ZERO,
        vat_rate: Decimal::ZERO,
        line_total: Decimal::ZERO,
    }
}

fn adresse(nom: &str, rue: &str, numero: &str, npa: &str, ville: &str) -> Address {
    Address {
        address_type: AddressType::Structured,
        name: nom.into(),
        line1: rue.into(),
        line2: numero.into(),
        postal_code: npa.into(),
        town: ville.into(),
        country: "CH".into(),
    }
}

/// Sous-total, TVA par taux arrondie au centime (taux nul écarté), total = HT + TVA + arrondi.
fn sommes(
    lignes: &[InvoiceLinePdf],
    arrondi: Decimal,
) -> (Decimal, Vec<InvoiceVatLinePdf>, Decimal) {
    let sous_total: Decimal = lignes.iter().map(|l| l.line_total).sum();
    let mut par_taux: Vec<InvoiceVatLinePdf> = Vec::new();
    for l in lignes.iter().filter(|l| l.vat_rate > Decimal::ZERO) {
        let tva = (l.line_total * l.vat_rate / dec!(100)).round_dp(2);
        match par_taux.iter_mut().find(|v| v.rate_percent == l.vat_rate) {
            Some(v) => v.amount += tva,
            None => par_taux.push(InvoiceVatLinePdf {
                rate_percent: l.vat_rate,
                amount: tva,
            }),
        }
    }
    let tva: Decimal = par_taux.iter().map(|v| v.amount).sum();
    (sous_total, par_taux, sous_total + tva + arrondi)
}

/// Une facture inventée : numéro, lignes, arrondi, conditions de paiement.
fn facture(
    numero: &str,
    lignes: Vec<InvoiceLinePdf>,
    arrondi: Decimal,
    conditions: Option<&str>,
) -> (QrBillData, InvoicePdfData) {
    let (subtotal_ht, vat_lines, total) = sommes(&lignes, arrondi);
    let data = QrBillData {
        creditor_iban: "CH4431999123000889012".into(),
        creditor: adresse(
            "Atelier Exemple Sàrl",
            "Rue des Essais",
            "12",
            "1000",
            "Lausanne",
        ),
        ultimate_debtor: Some(adresse(
            "Client Fictif SA",
            "Chemin du Modèle",
            "3",
            "1200",
            "Genève",
        )),
        amount: Some(total.round_dp(2)),
        currency: Currency::Chf,
        reference: Reference::Qrr(build_qrr(7, 1374).expect("QRR")),
        unstructured_message: Some(format!("Facture {numero}")),
        billing_information: None,
    };
    let invoice = InvoicePdfData {
        invoice_number: numero.into(),
        invoice_date: NaiveDate::from_ymd_opt(2026, 12, 1).unwrap(),
        due_date: NaiveDate::from_ymd_opt(2026, 12, 31),
        payment_terms: conditions.map(str::to_string),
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
            subtotal_ht,
            vat_lines.iter().map(|v| (v.rate_percent, v.amount)),
            arrondi,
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

/// `n` lignes chiffrées numérotées, aux taux donnés en alternance.
fn lignes(n: usize, prix: Decimal, taux: &[Decimal]) -> Vec<InvoiceLinePdf> {
    (0..n)
        .map(|i| {
            ligne(
                &format!("Prestation {:02}", i + 1),
                Decimal::from(i as i64 + 1),
                prix,
                taux[i % taux.len()],
            )
        })
        .collect()
}

/// Pose un arrondi à 5 centimes non nul sur la pièce (comme S2 de `rendu_avant_apres.rs`).
fn arrondir(data: &mut QrBillData, inv: &mut InvoicePdfData) {
    let brut = inv.pied.total;
    let arrondi = (brut * dec!(20)).round() / dec!(20) - brut;
    assert!(!arrondi.is_zero(), "la pièce doit porter un arrondi");
    inv.pied.arrondi = arrondi;
    inv.pied.total = brut + arrondi;
    data.amount = Some(inv.pied.total.round_dp(2));
}

/// Pose un rappel sur la pièce : `regle` déjà réglé (zéro : aucun), `frais`.
fn rappel(data: &mut QrBillData, inv: &mut InvoicePdfData, regle: Decimal, frais: Decimal) {
    let reste = inv.pied.total - regle;
    inv.reminder = Some(ReminderPdf {
        amount_settled: regle,
        amount_due: reste,
        fees: frais,
    });
    data.amount = Some((reste + frais).round_dp(2));
}

fn i18n_avoir() -> QrBillI18n {
    let mut i18n = QrBillI18n::default();
    i18n.entries.insert("invoice-pdf-title", "Avoir".into());
    i18n.entries
        .insert("invoice-pdf-number", "N° d'avoir".into());
    i18n
}

/// Une pièce : une facture (ou un rappel), ou un avoir.
// Dix pièces d'un test : la taille des variantes ne coûte rien.
#[allow(clippy::large_enum_variant)]
enum Piece {
    Facture(QrBillData, InvoicePdfData),
    Avoir(InvoicePdfData),
}

impl Piece {
    fn rendre(&self) -> Result<Vec<u8>, kesh_qrbill::QrBillError> {
        match self {
            Piece::Facture(data, inv) => {
                generate_qr_bill_pdf_with_date(data, inv, &libelles_des_references(), date_figee())
            }
            Piece::Avoir(inv) => {
                generate_credit_note_pdf_with_date(inv, &i18n_avoir(), date_figee())
            }
        }
    }

    /// La même pièce avec une ligne chiffrée de plus, en tête (sans TVA : le récapitulatif ne
    /// change pas de nombre de lignes).
    fn avec_une_rangee_de_plus(&self) -> Piece {
        let plus = |inv: &InvoicePdfData| {
            let mut inv = inv.clone();
            inv.lines.insert(
                0,
                ligne("Rangée de trop", dec!(1), dec!(1.00), Decimal::ZERO),
            );
            inv
        };
        match self {
            Piece::Facture(data, inv) => Piece::Facture(data.clone(), plus(inv)),
            Piece::Avoir(inv) => Piece::Avoir(plus(inv)),
        }
    }
}

/// Les dix pièces de l'AC-1b : `(nom, pièce, à la capacité exacte)`.
fn pieces() -> Vec<(&'static str, Piece, bool)> {
    let mut sortie = Vec::new();

    // P01 — un commentaire de plusieurs rangées (trois paragraphes) entre des lignes chiffrées.
    {
        let mut l = lignes(2, dec!(40.00), &[Decimal::ZERO]);
        l.insert(
            1,
            texte(
                LinePdfKind::Comment,
                "Travaux réalisés du 3 au 7 novembre.\nMatériel fourni par le client.\nGarantie de deux ans.",
            ),
        );
        let (data, inv) = facture("F-1374-0001", l, Decimal::ZERO, Some("30 jours net"));
        sortie.push((
            "P01-commentaire-plusieurs-rangees",
            Piece::Facture(data, inv),
            false,
        ));
    }

    // P02 — un titre de section en tête des lignes.
    {
        let mut l = lignes(3, dec!(55.00), &[dec!(8.10)]);
        l.insert(0, texte(LinePdfKind::Heading, "Phase 1 — Préparation"));
        let (data, inv) = facture("F-1374-0002", l, Decimal::ZERO, Some("30 jours net"));
        sortie.push(("P02-titre", Piece::Facture(data, inv), false));
    }

    // P03 — facture pleine à la capacité exacte avec deux lignes de récapitulatif (un taux :
    // sous-total et TVA) : 6 rangées, plancher 130 mm ; sans conditions de paiement.
    {
        let (data, inv) = facture(
            "F-1374-0003",
            lignes(6, dec!(20.00), &[dec!(8.10)]),
            Decimal::ZERO,
            None,
        );
        assert_eq!(inv.pied.taux_positifs().count(), 1);
        sortie.push((
            "P03-facture-pleine-recap-deux-lignes",
            Piece::Facture(data, inv),
            true,
        ));
    }

    // P04 — le rappel à la limite qui tient aujourd'hui : frais seuls (deux lignes de bloc,
    // 9 mm), sans récapitulatif : plancher 129 mm, 7 rangées (la septième pile à 129).
    {
        let (mut data, mut inv) = facture(
            "F-1374-0004",
            lignes(7, dec!(30.00), &[Decimal::ZERO]),
            Decimal::ZERO,
            Some("30 jours net"),
        );
        rappel(&mut data, &mut inv, Decimal::ZERO, dec!(20.00));
        sortie.push(("P04-rappel-a-la-limite", Piece::Facture(data, inv), true));
    }

    // P05 — conditions de paiement longues, tassées sur `SEP_Y + 5` (7 rangées sans
    // récapitulatif : total à 117 mm, conditions à 109 → 110).
    {
        let (data, inv) = facture(
            "F-1374-0005",
            lignes(7, dec!(15.00), &[Decimal::ZERO]),
            Decimal::ZERO,
            Some("Payable à 30 jours net, sans escompte ; intérêt moratoire de 5 % dès l'échéance"),
        );
        sortie.push((
            "P05-conditions-de-paiement",
            Piece::Facture(data, inv),
            false,
        ));
    }

    // P06 — avoir avec commentaire, titre et lignes vides intérieures (plancher 15 mm, sans
    // section de paiement).
    {
        let mut l = vec![texte(LinePdfKind::Heading, "Retour de marchandise")];
        l.extend(lignes(3, dec!(12.50), &[dec!(8.10), dec!(2.60)]));
        l.push(texte(
            LinePdfKind::Comment,
            "Articles retournés en bon état.\n\n\nCrédit à valoir sur la prochaine commande.",
        ));
        l.extend(lignes(2, dec!(7.00), &[dec!(8.10)]));
        let (_, mut inv) = facture("AV-1374-0001", l, Decimal::ZERO, None);
        inv.origin_reference = Some("F-1374-0099".into());
        inv.due_date = None;
        sortie.push((
            "P06-avoir-commentaire-titre-lignes-vides",
            Piece::Avoir(inv),
            false,
        ));
    }

    // P07 — rappel aux quatre lignes de bloc (règlement partiel et frais, 18 mm) avec deux
    // lignes de récapitulatif : plancher 148 mm, 3 rangées.
    {
        let (mut data, mut inv) = facture(
            "F-1374-0007",
            lignes(3, dec!(100.00), &[dec!(8.10)]),
            Decimal::ZERO,
            Some("30 jours net"),
        );
        rappel(&mut data, &mut inv, dec!(200.00), dec!(20.00));
        sortie.push((
            "P07-rappel-quatre-lignes-de-bloc",
            Piece::Facture(data, inv),
            true,
        ));
    }

    // P08 — récapitulatif de cinq lignes (sous-total, trois taux, arrondi) : plancher
    // 143,5 mm, 4 rangées.
    {
        let (mut data, mut inv) = facture(
            "F-1374-0008",
            lignes(4, dec!(33.31), &[dec!(8.10), dec!(2.60), dec!(3.80)]),
            Decimal::ZERO,
            Some("30 jours net"),
        );
        arrondir(&mut data, &mut inv);
        assert_eq!(inv.pied.taux_positifs().count(), 3);
        sortie.push((
            "P08-recap-cinq-lignes-arrondi",
            Piece::Facture(data, inv),
            true,
        ));
    }

    // P09 — un commentaire dont la dernière rangée tombe pile au plancher : récapitulatif de
    // quatre lignes (sous-total, trois taux), plancher 139 mm ; rangées 159 à 139, la
    // cinquième (la dernière du commentaire) à 139, admise (garde `ty < plancher`).
    {
        let mut l = lignes(3, dec!(45.00), &[dec!(8.10), dec!(2.60), dec!(3.80)]);
        l.push(texte(
            LinePdfKind::Comment,
            "Merci de votre confiance.\nLivraison franco domicile.",
        ));
        let (data, inv) = facture("F-1374-0009", l, Decimal::ZERO, Some("30 jours net"));
        assert_eq!(inv.pied.taux_positifs().count(), 3);
        sortie.push((
            "P09-commentaire-au-plancher",
            Piece::Facture(data, inv),
            true,
        ));
    }

    // P10 — conditions de paiement avec rappel : le chevauchement préexistant que D1 fige
    // (règlement partiel, deux lignes de bloc, plancher 129 mm ; 7 rangées ; total à 117 mm,
    // bloc à 112,5 et 108, conditions tassées de 100 à 110 mm, sur le bloc).
    {
        let (mut data, mut inv) = facture(
            "F-1374-0010",
            lignes(7, dec!(25.00), &[Decimal::ZERO]),
            Decimal::ZERO,
            Some("30 jours net"),
        );
        rappel(&mut data, &mut inv, dec!(100.00), Decimal::ZERO);
        sortie.push((
            "P10-conditions-avec-rappel",
            Piece::Facture(data, inv),
            true,
        ));
    }

    sortie
}

/// Rend chaque pièce, l'écrit ou la compare selon `mode` dans `dossier` ; rend les écarts par
/// pièce. Story 85-11 (C-11-14) : en écriture, la stabilité de deux rendus vaut pour tout
/// dossier ; « une page » et « une rangée de plus refusée » ne valent que pour le jeu d'avant
/// la pagination.
fn verifier(mode: ModeReferences, dossier: &Path) -> Vec<String> {
    let jeu_d_avant = dossier == dossier_des_references();
    let mut ecarts = Vec::new();
    for (nom, piece, a_la_capacite) in pieces() {
        let pdf = piece
            .rendre()
            .unwrap_or_else(|e| panic!("{nom} : rendu refusé : {e}"));
        // Une capture écrit le vrai rendu ; une comparaison lit le rendu ramené (120-6b).
        let pdf = match mode {
            ModeReferences::Ecrire => pdf,
            ModeReferences::Comparer => montants_ramenes_a_gauche(&pdf, EN_TETES_ANGLAIS),
        };
        let obtenue = empreinte(&pdf);
        if mode == ModeReferences::Ecrire {
            let second = empreinte(&piece.rendre().expect("second rendu"));
            assert_eq!(obtenue, second, "{nom} : deux rendus, deux empreintes");
        }
        if mode == ModeReferences::Ecrire && jeu_d_avant {
            assert_eq!(obtenue.pages, 1, "{nom} : une page attendue");
            if a_la_capacite {
                assert!(
                    piece.avec_une_rangee_de_plus().rendre().is_err(),
                    "{nom} : une rangée de plus devait être refusée avant la story"
                );
            }
        }
        let chemin = dossier.join(format!("{nom}.empreinte"));
        for e in ecrire_ou_comparer(mode, &chemin, &obtenue) {
            ecarts.push(format!("{nom} : {e}"));
        }
    }
    ecarts
}

/// **T0** — capture (`KESH_REFERENCES=ecrire`) ou relecture (`comparer`) des références de
/// l'AC-1b. Ne se lance qu'à la main.
#[test]
#[ignore = "capture des références d'une page (étape 0 de fix-1374) : KESH_REFERENCES=ecrire|comparer"]
fn capturer_references_une_page() {
    let ecarts = verifier(mode_references(), &dossier_des_references());
    assert!(
        ecarts.is_empty(),
        "écarts à la référence :\n{}",
        ecarts.join("\n")
    );
}

/// **T5 (Story 85-11, C-11-14)** — capture (`KESH_REFERENCES=ecrire`) ou relecture des
/// références `une-page-apres-85-11/`, dans un dossier neuf. Ne se lance qu'à la main.
#[test]
#[ignore = "capture des références d'une page de la 85-11 : KESH_REFERENCES=ecrire|comparer"]
fn capturer_references_une_page_apres_85_11() {
    let dossier = dossier_apres_85_11();
    let mode = mode_references();
    let ecarts = verifier(mode, &dossier);
    if mode == ModeReferences::Ecrire {
        kesh_qrbill::empreinte::ecrire_sans_ecraser(
            &dossier.join("sources.sha256"),
            &kesh_qrbill::empreinte::sources_sha256(
                &Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("../..")
                    .canonicalize()
                    .expect("racine du dépôt"),
                &[
                    "crates/kesh-qrbill/src/pdf.rs",
                    "crates/kesh-qrbill/src/types.rs",
                    "crates/kesh-qrbill/src/fixtures.rs",
                    "crates/kesh-qrbill/src/largeurs.rs",
                    "crates/kesh-qrbill/src/texte.rs",
                    "crates/kesh-qrbill/src/generator.rs",
                ],
            ),
        );
    }
    assert!(
        ecarts.is_empty(),
        "écarts à la référence :\n{}",
        ecarts.join("\n")
    );
}

/// **AC-1b (fix-1374), réécrit par la Story 85-11 (AC-13, C-11-11)** — les dix pièces se
/// rendent comme à leur capture de la 85-11 (empreinte exacte, `une-page-apres-85-11/`), et
/// leur écart au rendu d'avant la pagination (`une-page-avant-1374/`, gelé) n'est fait que
/// d'écarts classés (C-8) ; le tableau des écarts admis s'imprime (`--no-capture`).
#[test]
fn dix_pieces_d_une_page_se_rendent_comme_avant_la_pagination() {
    let mut rouges = Vec::new();
    for (nom, piece, _) in pieces() {
        let pdf = montants_ramenes_a_gauche(&piece.rendre().expect("rendu"), EN_TETES_ANGLAIS);
        let chemin = dossier_des_references().join(format!("{nom}.empreinte"));
        let avant = kesh_qrbill::empreinte::Empreinte::relire(
            &std::fs::read_to_string(&chemin).expect("référence"),
        )
        .expect("empreinte relue")
        .textes;
        let qr = matches!(piece, Piece::Facture(..));
        let classement = classer_les_ecarts(&avant, &textes_par_page(&pdf), qr);
        for a in &classement.admis {
            println!("une-page-avant-1374 {nom} : {a}");
        }
        for e in classement.non_classes {
            rouges.push(format!("{nom} : {e}"));
        }
    }
    rouges.extend(verifier(ModeReferences::Comparer, &dossier_apres_85_11()));
    assert!(
        rouges.is_empty(),
        "le rendu d'une pièce a changé hors des catégories admises :\n{}",
        rouges.join("\n")
    );
}
