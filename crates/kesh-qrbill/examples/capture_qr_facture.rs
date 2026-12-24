//! Les QR-factures de la recette visuelle (Stories 36-12a et 44-1a, #944) : des PDF de
//! fixtures **synthétiques**, en français, en allemand et en anglais, écrits dans le répertoire donné en
//! argument, pour être rendus en PNG et comparés aux échantillons de SIX.
//!
//! ```sh
//! scripts/mem-guard.sh cargo run -p kesh-qrbill --example capture_qr_facture -- <répertoire>
//! mutool draw -r 150 -o <png> <pdf>
//! ```
//!
//! Les libellés sont ceux des `messages.ftl` de `kesh-i18n`, lus à la compilation : la
//! capture montre ce que la production imprime, langue par langue. Aucune donnée réelle :
//! les adresses et l'IBAN sont ceux des exemples de la directive.
//!
//! Story 49-1b (#1242, AC12) : en plus, les pièces à **ligne de commentaire**, en français
//! (`49-1b-*.pdf`) — commentaire entre deux lignes, sur plusieurs paragraphes, long et
//! coupé, sur un avoir, titre de section (rendu comme un commentaire jusqu'à la 49-3) — et,
//! en témoin, une facture de lignes chiffrées seulement.
//!
//! Story 85-6 (AC-15) : les pièces `85-6-*.pdf` — facture à deux taux avec son pied (en
//! français et en allemand), exportation (mention, sans pied), prestation à l'étranger à un
//! client de l'UE (mention 221, N° TVA du client, pays), avoir, pièce ancienne au format
//! compact, émetteur assujetti sans IDE (N° TVA dans le bloc de droite).
//!
//! Story 85-9 : `85-9-deux-taux-en.pdf`, la facture à deux taux en anglais (espace avant « % »).
//!
//! Story 85-8a2 (T7) : les rappels `85-8a2-rappel-*.pdf`, en français — une facture codée de
//! une à sept lignes, bloc complet : les étapes 0 à 4 du repli du bloc du rappel.
//!
//! fix-1374 (#1374) : les pièces de plusieurs pages, en français (`1374-*.pdf`).
//!
//! Story 85-11 (AC-17) : `85-11-*.pdf`, en français — une facture à QR-facture au pied long
//! (trois taux, arrondi, autoliquidation et deux mentions, conditions de trois lignes, N° TVA
//! et pays du client) aux cas (A), (B) et (C) de la pagination, et son rappel (bloc complet).

use std::path::PathBuf;

use chrono::NaiveDate;
use kesh_qrbill::fixtures::{piece_de_test, pied_code, pied_par_ligne};
use kesh_qrbill::validation::build_qrr;
use kesh_qrbill::{
    Address, AddressType, Currency, InvoiceLinePdf, InvoicePdfData, LangueTaux, LinePdfKind,
    MentionTva, QrBillData, QrBillI18n, Reference, ReminderPdf, generate_credit_note_pdf_with_date,
    generate_qr_bill_pdf_with_date,
};
use printpdf::OffsetDateTime;
use rust_decimal::Decimal;

/// Les trois langues de la capture, avec leur fichier de traductions (l'allemand depuis la
/// Story 44-1a, AC14 : ses libellés sont les plus larges).
const LANGUES: [(&str, &str); 3] = [
    (
        "fr",
        include_str!("../../kesh-i18n/locales/fr-CH/messages.ftl"),
    ),
    (
        "de",
        include_str!("../../kesh-i18n/locales/de-CH/messages.ftl"),
    ),
    (
        "en",
        include_str!("../../kesh-i18n/locales/en-CH/messages.ftl"),
    ),
];

/// Une adresse de type S en Suisse, la seule que la production imprime.
fn adresse(nom: &str, rue: &str, numero: &str, npa: &str, localite: &str) -> Address {
    Address {
        address_type: AddressType::Structured,
        name: nom.into(),
        line1: rue.into(),
        line2: numero.into(),
        postal_code: npa.into(),
        town: localite.into(),
        country: "CH".into(),
    }
}

/// Une fixture de la capture : son nom de fichier, et ses données.
struct Fixture {
    nom: &'static str,
    donnees: QrBillData,
}

/// Une adresse de type S à l'étranger.
fn adresse_etrangere(
    nom: &str,
    rue: &str,
    numero: &str,
    npa: &str,
    localite: &str,
    pays: &str,
) -> Address {
    Address {
        country: pays.into(),
        ..adresse(nom, rue, numero, npa, localite)
    }
}

/// Les fixtures : ordinaire (référence QRR), rue longue, sans référence (IBAN simple) ; et,
/// depuis la Story 44-1a, une adresse réaliste de neuf lignes au récépissé (la rue y est
/// omise, palier R1) et le pire cas (paliers R4 et P3).
fn fixtures() -> Vec<Fixture> {
    let rue_longue = "Chemin des Trois-Fontaines de la Vieille Tour du Haut-Plateau";
    let base = QrBillData {
        creditor_iban: "CH4431999123000889012".into(),
        creditor: adresse("Robert Schneider SA", "Rue du Lac", "1268", "2501", "Biel"),
        ultimate_debtor: Some(adresse(
            "Pia Rutschmann",
            "Marktgasse",
            "28",
            "9400",
            "Rorschach",
        )),
        amount: Some(Decimal::new(129_240, 2)),
        currency: Currency::Chf,
        reference: Reference::Qrr(build_qrr(42, 100).expect("référence QRR")),
        unstructured_message: Some("Facture F-2026-0042".into()),
        billing_information: None,
    };
    // Le pire cas de la fiche 44-1a (AC5) : noms de 70 `W`, rue de 70 `W` et numéro de 16
    // chiffres, NPA étranger de 16 `W` et localité de 35 `W`, message de 139 caractères en
    // huit mots qui ne tiennent jamais à deux sur une ligne de 87 mm.
    let pire = adresse_etrangere(
        &"W".repeat(70),
        &"W".repeat(70),
        "1234567890123456",
        &"W".repeat(16),
        &"W".repeat(35),
        "DE",
    );
    let message_de_huit_lignes = [17, 16, 17, 16, 17, 16, 17, 16]
        .map(|n| "W".repeat(n))
        .join(" ");
    vec![
        Fixture {
            nom: "ordinaire",
            donnees: base.clone(),
        },
        Fixture {
            nom: "rue-longue",
            donnees: QrBillData {
                creditor: adresse("Robert Schneider SA", rue_longue, "12", "2501", "Biel"),
                ultimate_debtor: Some(adresse(
                    "Pia Rutschmann",
                    rue_longue,
                    "12",
                    "9400",
                    "Rorschach",
                )),
                ..base.clone()
            },
        },
        Fixture {
            nom: "sans-reference",
            donnees: QrBillData {
                creditor_iban: "CH9300762011623852957".into(),
                reference: Reference::None,
                ..base.clone()
            },
        },
        Fixture {
            nom: "realiste-r1",
            donnees: QrBillData {
                creditor: adresse(
                    "Fondation suisse pour la protection du paysage",
                    "Chemin des Trois-Fontaines de la Vieille Tour",
                    "12",
                    "2501",
                    "Biel",
                ),
                ultimate_debtor: Some(adresse(
                    "Coopérative d'habitation des Jardins du Lac",
                    "Marktgasse",
                    "28",
                    "9400",
                    "Rorschach",
                )),
                ..base.clone()
            },
        },
        Fixture {
            nom: "pire-cas",
            donnees: QrBillData {
                creditor: pire.clone(),
                ultimate_debtor: Some(pire),
                unstructured_message: Some(message_de_huit_lignes),
                ..base
            },
        },
    ]
}

/// Le corps de la facture, le même pour toutes les fixtures.
fn facture() -> InvoicePdfData {
    InvoicePdfData {
        invoice_number: "F-2026-0042".into(),
        invoice_date: NaiveDate::from_ymd_opt(2026, 4, 14).expect("date"),
        due_date: NaiveDate::from_ymd_opt(2026, 5, 14),
        payment_terms: Some("30 jours net".into()),
        creditor_name: "Robert Schneider SA".into(),
        creditor_address_lines: vec!["Rue du Lac 1268".into(), "2501 Biel".into()],
        creditor_ide: Some("CHE-123.456.789".into()),
        debtor_name: "Pia Rutschmann".into(),
        debtor_address_lines: vec!["Marktgasse 28".into(), "9400 Rorschach".into()],
        ..piece_de_test(vec![InvoiceLinePdf {
            kind: LinePdfKind::Priced,
            description: "Conseil".into(),
            quantity: Decimal::new(10, 0),
            unit_price: Decimal::new(12_000, 2),
            vat_rate: Decimal::new(770, 2),
            line_total: Decimal::new(120_000, 2),
        }])
    }
}

/// Une ligne de la capture 49-1b : `kind`, description, quantité, prix (centimes), taux (centièmes).
fn ligne_49(
    kind: LinePdfKind,
    description: &str,
    quantite: i64,
    prix: i64,
    taux: i64,
) -> InvoiceLinePdf {
    let (quantity, unit_price, vat_rate) = (
        Decimal::new(quantite, 0),
        Decimal::new(prix, 2),
        Decimal::new(taux, 2),
    );
    InvoiceLinePdf {
        kind,
        description: description.into(),
        quantity,
        unit_price,
        vat_rate,
        line_total: quantity * unit_price,
    }
}

/// Une facture de la capture 49-1b, ses sommes faites comme `kesh-api` les fait (toutes les
/// lignes ; une ligne non chiffrée porte zéro), arrondi à 5 centimes compris : le réglage
/// par défaut d'une société (revue P1, L3).
fn facture_49(numero: &str, lines: Vec<InvoiceLinePdf>) -> InvoicePdfData {
    let brut = pied_par_ligne(&lines, Decimal::ZERO).brut;
    let vingt = Decimal::new(20, 0);
    let rounding = (brut * vingt).round() / vingt - brut;
    InvoicePdfData {
        invoice_number: numero.into(),
        pied: pied_par_ligne(&lines, rounding),
        lines,
        ..facture()
    }
}

/// Une ligne chiffrée d'une unité de la capture 85-6 : description, prix (centimes), taux
/// (centièmes).
fn ligne_85(description: &str, prix: i64, taux: i64) -> InvoiceLinePdf {
    ligne_49(LinePdfKind::Priced, description, 1, prix, taux)
}

/// Les pièces de la recette visuelle de la Story 85-6 : `(nom, langue, avoir ?, corps)`.
/// Pièces codées (code 1) sauf la pièce ancienne au format compact.
fn pieces_85_6() -> Vec<(&'static str, &'static str, bool, InvoicePdfData)> {
    let deux_taux = vec![
        ligne_85("Conseil", 100_000, 810),
        ligne_85("Livres", 20_000, 260),
    ];
    let codee =
        |numero: &str, lignes: Vec<InvoiceLinePdf>, mentions: Vec<MentionTva>| InvoicePdfData {
            invoice_number: numero.into(),
            pied: pied_code(&lignes, Decimal::ZERO, 1),
            lines: lignes,
            mentions,
            creditor_vat_number: Some("CHE-123.456.789 TVA".into()),
            ..facture()
        };
    let mut allemand = codee("F-2026-0201", deux_taux.clone(), vec![]);
    allemand.creditor_vat_number = Some("CHE-123.456.789 MWST".into());
    let mut ue = codee(
        "F-2026-0203",
        vec![ligne_85("Conseil (prestation à l'étranger)", 250_000, 0)],
        vec![MentionTva::ALetranger],
    );
    ue.debtor_name = "Muster GmbH".into();
    ue.debtor_address_lines = vec!["Hauptstrasse 1".into(), "10115 Berlin".into()];
    ue.debtor_vat_number = Some("DE123456789".into());
    ue.supply_country = Some("DE".into());
    let mut avoir = codee("AV-2026-0201", deux_taux.clone(), vec![]);
    avoir.origin_reference = Some("F-2026-0201".into());
    avoir.due_date = None;
    avoir.payment_terms = None;
    let anciennes: Vec<InvoiceLinePdf> = (1..=5)
        .map(|i| {
            ligne_49(
                LinePdfKind::Priced,
                &format!("Prestation {i}"),
                i,
                3_331,
                if i % 2 == 1 { 810 } else { 260 },
            )
        })
        .collect();
    // Revue P3, L-4 — une pièce sans code pleine à la ligne près (huit lignes sans TVA),
    // aux conditions longues : au rendu, elles se réduisent à une ligne terminée par « … ».
    let huit: Vec<InvoiceLinePdf> = (1..=8)
        .map(|i| ligne_85(&format!("Prestation {i}"), 5_000, 0))
        .collect();
    let reduites = InvoicePdfData {
        invoice_number: "F-2026-0206".into(),
        pied: pied_par_ligne(&huit, Decimal::ZERO),
        lines: huit,
        payment_terms: Some(
            "Payable dans les trente jours, net, par virement sur le compte indiqué ci-dessous ; \
             passé ce délai, un intérêt moratoire de cinq pour cent l'an est dû."
                .into(),
        ),
        ..facture()
    };
    let mut sans_ide = codee("F-2026-0205", deux_taux.clone(), vec![]);
    sans_ide.creditor_ide = None;
    vec![
        (
            "85-6-deux-taux-fr",
            "fr",
            false,
            codee("F-2026-0201", deux_taux.clone(), vec![]),
        ),
        ("85-6-deux-taux-de", "de", false, allemand),
        // Story 85-9 (#2053) — la même facture en anglais : une espace avant « % ».
        (
            "85-9-deux-taux-en",
            "en",
            false,
            codee("F-2026-0207", deux_taux.clone(), vec![]),
        ),
        (
            "85-6-exportation-fr",
            "fr",
            false,
            codee(
                "F-2026-0202",
                vec![ligne_85("Machine exportée", 500_000, 0)],
                vec![MentionTva::Exoneree],
            ),
        ),
        ("85-6-client-ue-fr", "fr", false, ue),
        ("85-6-avoir-fr", "fr", true, avoir),
        (
            "85-6-piece-ancienne-compact-fr",
            "fr",
            false,
            facture_49("F-2026-0204", anciennes),
        ),
        ("85-6-sans-ide-fr", "fr", false, sans_ide),
        ("85-6-conditions-reduites-fr", "fr", false, reduites),
    ]
}

/// Les pièces de la recette visuelle de la Story 49-1b : `(nom, avoir ?, corps)`.
fn pieces_49_1b() -> Vec<(&'static str, bool, InvoicePdfData)> {
    use LinePdfKind::{Comment, Heading, Priced};
    let entre_deux = vec![
        ligne_49(Priced, "Loyer du mois de novembre", 1, 120_000, 0),
        ligne_49(
            Comment,
            "Appartement 3 pièces, 2e étage, rue du Lac 12",
            0,
            0,
            0,
        ),
        ligne_49(Priced, "Charges forfaitaires", 1, 18_000, 0),
    ];
    let paragraphes = vec![
        ligne_49(Priced, "Conseil stratégique", 4, 15_000, 810),
        ligne_49(
            Comment,
            "Prestations de novembre :\n- atelier du 4 novembre\n\n- suivi téléphonique",
            0,
            0,
            0,
        ),
    ];
    let long = vec![
        ligne_49(Priced, "Travaux de peinture", 1, 95_000, 810),
        ligne_49(
            Comment,
            "Selon devis du 2 octobre accepté le 9 octobre. Les travaux comprennent la \
             préparation des supports, deux couches de peinture acrylique mate sur les murs \
             et le plafond du séjour, la protection des sols et l'évacuation des déchets. \
             Garantie de deux ans sur l'adhérence, hors dégâts d'eau.",
            0,
            0,
            0,
        ),
    ];
    let titre = vec![
        ligne_49(Heading, "Travaux du lot B", 0, 0, 0),
        ligne_49(Priced, "Peinture du séjour", 1, 95_000, 810),
        ligne_49(Priced, "Ponçage des boiseries", 3, 4_500, 810),
    ];
    // Le témoin : la facture S2 de l'AC1 (cinq lignes à 33.31, deux taux, arrondi -0.02).
    let temoin = (1..=5)
        .map(|i| {
            ligne_49(
                Priced,
                &format!("Prestation {i}"),
                i,
                3_331,
                if i % 2 == 1 { 810 } else { 260 },
            )
        })
        .collect();
    let mut avoir = facture_49("AV-2026-0003", entre_deux.clone());
    avoir.origin_reference = Some("F-2026-0101".into());
    avoir.due_date = None;
    avoir.payment_terms = None;
    vec![
        (
            "49-1b-commentaire-entre-deux-lignes",
            false,
            facture_49("F-2026-0101", entre_deux),
        ),
        (
            "49-1b-commentaire-paragraphes",
            false,
            facture_49("F-2026-0102", paragraphes),
        ),
        (
            "49-1b-commentaire-long",
            false,
            facture_49("F-2026-0103", long),
        ),
        ("49-1b-avoir-commentaire", true, avoir),
        (
            "49-1b-titre-de-section",
            false,
            facture_49("F-2026-0104", titre),
        ),
        (
            "49-1b-temoin-chiffre",
            false,
            facture_49("F-2026-0105", temoin),
        ),
    ]
}

/// Story 85-8a2 (T7) — les rappels de la recette du repli : une facture codée à un taux, avec
/// ou sans mention, conditions de paiement longues, bloc complet (réglé 1000.00, reste 286.20,
/// frais 20.00), de une à sept lignes : selon la place, le rendu passe par les étapes 0 à 4 du
/// repli. Nom : `85-8a2-rappel-<mentions>m-<lignes>l`.
fn pieces_85_8a2() -> Vec<(String, InvoicePdfData)> {
    let mut out = Vec::new();
    for mentions in [0usize, 1] {
        for n in 1..=7 {
            let lignes: Vec<InvoiceLinePdf> = (1..=n)
                .map(|i| ligne_85(&format!("Prestation {i}"), 10_000, 810))
                .collect();
            out.push((
                format!("85-8a2-rappel-{mentions}m-{n}l"),
                InvoicePdfData {
                    invoice_number: format!("F-2026-02{n:02}"),
                    pied: pied_code(&lignes, Decimal::ZERO, 1),
                    lines: lignes,
                    mentions: [MentionTva::ALetranger][..mentions].to_vec(),
                    payment_terms: Some(
                        "Payable dans les trente jours, net, par virement sur le compte \
                         indiqué ci-dessous, sans escompte"
                            .into(),
                    ),
                    reminder: Some(ReminderPdf {
                        amount_settled: Decimal::new(100_000, 2),
                        amount_due: Decimal::new(28_620, 2),
                        fees: Decimal::new(2_000, 2),
                    }),
                    ..facture()
                },
            ));
        }
    }
    // L'étape 0 : une ligne, conditions courtes — le bloc complet sous le total.
    let mut etape_0 = out[0].1.clone();
    etape_0.payment_terms = Some("30 jours net".into());
    out.push(("85-8a2-rappel-etape-0".into(), etape_0));
    out
}

/// `n` lignes chiffrées « Prestation i » au taux donné (centièmes), de prix croissants.
fn prestations_1374(n: i64, taux: i64) -> Vec<InvoiceLinePdf> {
    (1..=n)
        .map(|i| {
            ligne_49(
                LinePdfKind::Priced,
                &format!("Prestation {i}"),
                1,
                1_000 + 100 * i,
                taux,
            )
        })
        .collect()
}

/// Un commentaire de `k` lignes de texte.
fn commentaire_1374(k: usize) -> InvoiceLinePdf {
    let texte = (1..=k)
        .map(|i| format!("Note de chantier, paragraphe {i}"))
        .collect::<Vec<_>>()
        .join("\n");
    ligne_49(LinePdfKind::Comment, &texte, 0, 0, 0)
}

/// Les pièces de la recette visuelle de fix-1374 (#1374) : `(nom, avoir ?, corps)`. Factures
/// de deux et trois pages, section de paiement seule en dernière page (cas (B)), bloc de fin
/// seul avec la section (cas (C)), rappel de deux pages, avoir de plusieurs pages, commentaire
/// déplacé entier, page 1 qui reporte 0.00.
fn pieces_fix_1374() -> Vec<(&'static str, bool, InvoicePdfData)> {
    let rappel = |mut f: InvoicePdfData| {
        f.reminder = Some(ReminderPdf {
            amount_settled: Decimal::new(10_000, 2),
            amount_due: f.pied.total - Decimal::new(10_000, 2),
            fees: Decimal::new(2_000, 2),
        });
        f
    };
    let mut commentaire_deplace = prestations_1374(22, 810);
    commentaire_deplace.insert(20, commentaire_1374(10));
    let mut report_nul = vec![commentaire_1374(30)];
    report_nul.extend(prestations_1374(3, 810));
    let mut trois_taux = prestations_1374(27, 810);
    for (i, l) in trois_taux.iter_mut().enumerate() {
        l.vat_rate = [
            Decimal::new(810, 2),
            Decimal::new(260, 2),
            Decimal::new(380, 2),
        ][i % 3];
    }
    let mut avoir = facture_49("AV-2026-0074", prestations_1374(60, 810));
    avoir.origin_reference = Some("F-2026-0174".into());
    avoir.due_date = None;
    avoir.payment_terms = None;
    vec![
        (
            "1374-deux-pages",
            false,
            facture_49("F-2026-0170", prestations_1374(35, 810)),
        ),
        (
            "1374-trois-pages",
            false,
            facture_49("F-2026-0171", prestations_1374(80, 810)),
        ),
        (
            "1374-cas-b-sans-tva-15-lignes",
            false,
            facture_49("F-2026-0172", prestations_1374(15, 0)),
        ),
        (
            "1374-cas-b-avec-tva-8-lignes",
            false,
            facture_49("F-2026-0173", prestations_1374(8, 810)),
        ),
        (
            "1374-cas-c-rappel-trois-taux",
            false,
            rappel(facture_49("F-2026-0175", trois_taux)),
        ),
        (
            "1374-rappel-deux-pages",
            false,
            rappel(facture_49("F-2026-0176", prestations_1374(40, 810))),
        ),
        ("1374-avoir-plusieurs-pages", true, avoir),
        (
            "1374-commentaire-deplace",
            false,
            facture_49("F-2026-0177", commentaire_deplace),
        ),
        (
            "1374-page-1-reporte-zero",
            false,
            facture_49("F-2026-0178", report_nul),
        ),
    ]
}

/// Les pièces de la recette visuelle de la Story 85-11 : `(nom, corps)`, en français.
fn pieces_85_11() -> Vec<(&'static str, InvoicePdfData)> {
    let pied_long = |numero: &str, n: i64| {
        let lignes: Vec<InvoiceLinePdf> = (1..=n)
            .map(|i| {
                ligne_85(
                    &format!("Prestation {i:02}"),
                    3_331,
                    [810, 260, 380][(i % 3) as usize],
                )
            })
            .collect();
        let brut = pied_code(&lignes, Decimal::ZERO, 1).brut;
        let vingt = Decimal::new(20, 0);
        let arrondi = (brut * vingt).round() / vingt - brut;
        InvoicePdfData {
            invoice_number: numero.into(),
            pied: pied_code(&lignes, arrondi, 1),
            lines: lignes,
            mentions: vec![
                MentionTva::ALetranger,
                MentionTva::Autoliquidation,
                MentionTva::Exclue,
            ],
            payment_terms: Some(
                "Payable dans les trente jours, net, par virement sur le compte indiqué \
                 ci-dessous ; passé ce délai, un intérêt moratoire de cinq pour cent l'an est dû."
                    .into(),
            ),
            creditor_vat_number: Some("CHE-123.456.789 TVA".into()),
            debtor_name: "Muster GmbH".into(),
            debtor_address_lines: vec!["Hauptstrasse 1".into(), "10115 Berlin".into()],
            debtor_vat_number: Some("DE123456789".into()),
            supply_country: Some("DE".into()),
            ..facture()
        }
    };
    let mut rappel = pied_long("F-2026-1104", 3);
    rappel.reminder = Some(ReminderPdf {
        amount_settled: Decimal::new(5_000, 2),
        amount_due: rappel.pied.total - Decimal::new(5_000, 2),
        fees: Decimal::new(2_000, 2),
    });
    vec![
        ("85-11-pied-long-cas-a", pied_long("F-2026-1101", 1)),
        ("85-11-pied-long-cas-b", pied_long("F-2026-1102", 6)),
        ("85-11-pied-long-cas-c", pied_long("F-2026-1103", 26)),
        ("85-11-rappel-pied-long", rappel),
    ]
}

fn main() {
    let dossier: PathBuf = std::env::args_os()
        .nth(1)
        .expect("usage : capture_qr_facture <répertoire>")
        .into();
    std::fs::create_dir_all(&dossier).expect("répertoire de sortie");
    let date = OffsetDateTime::from_unix_timestamp(1_767_225_600).expect("date fixe");
    // Story 49-1b — les pièces à commentaire, en français.
    let fr = QrBillI18n::depuis_ftl(LANGUES[0].1);
    let mut fr_avoir = fr.clone();
    fr_avoir.entries.insert("invoice-pdf-title", "Avoir".into());
    fr_avoir
        .entries
        .insert("invoice-pdf-number", "N° d'avoir".into());
    let base = fixtures().remove(0).donnees;
    for (nom, est_avoir, corps) in pieces_49_1b().into_iter().chain(pieces_fix_1374()) {
        let pdf = if est_avoir {
            generate_credit_note_pdf_with_date(&corps, &fr_avoir, date)
        } else {
            // Un rappel se paie de son reste dû et de ses frais.
            let montant = corps
                .reminder
                .as_ref()
                .map_or(corps.pied.total, |r| r.amount_due + r.fees);
            let donnees = QrBillData {
                amount: Some(montant.round_dp(2)),
                unstructured_message: Some(format!("Facture {}", corps.invoice_number)),
                ..base.clone()
            };
            generate_qr_bill_pdf_with_date(&donnees, &corps, &fr, date)
        }
        .expect("PDF 49-1b rendu");
        let chemin = dossier.join(format!("{nom}.pdf"));
        std::fs::write(&chemin, pdf).expect("PDF écrit");
        println!("{}", chemin.display());
    }
    // Story 85-6 — le pied, les mentions et les numéros TVA (AC-15).
    for (nom, langue, est_avoir, corps) in pieces_85_6() {
        let (code, ftl) = LANGUES
            .iter()
            .find(|(l, _)| *l == langue)
            .expect("langue de la capture");
        let langue_taux = match *code {
            "fr" => LangueTaux::Fr,
            "de" => LangueTaux::De,
            _ => LangueTaux::En,
        };
        let i18n = QrBillI18n::depuis_ftl(ftl).avec_langue_taux(langue_taux);
        let pdf = if est_avoir {
            let mut i18n = i18n;
            i18n.entries.insert("invoice-pdf-title", "Avoir".into());
            i18n.entries
                .insert("invoice-pdf-number", "N° d'avoir".into());
            generate_credit_note_pdf_with_date(&corps, &i18n, date)
        } else {
            let donnees = QrBillData {
                amount: Some(corps.pied.total.round_dp(2)),
                unstructured_message: Some(format!("Facture {}", corps.invoice_number)),
                ..base.clone()
            };
            generate_qr_bill_pdf_with_date(&donnees, &corps, &i18n, date)
        }
        .expect("PDF 85-6 rendu");
        let chemin = dossier.join(format!("{nom}.pdf"));
        std::fs::write(&chemin, pdf).expect("PDF écrit");
        println!("{}", chemin.display());
    }
    // Story 85-8a2 — les rappels du repli ; une pièce dont la facture ne loge plus est sautée.
    let fr_taux = QrBillI18n::depuis_ftl(LANGUES[0].1).avec_langue_taux(LangueTaux::Fr);
    // Story 85-11 — le pied long au-dessus de la section de paiement (AC-17).
    for (nom, corps) in pieces_85_11() {
        let montant = corps
            .reminder
            .as_ref()
            .map_or(corps.pied.total, |r| r.amount_due + r.fees);
        let donnees = QrBillData {
            amount: Some(montant.round_dp(2)),
            unstructured_message: Some(format!("Facture {}", corps.invoice_number)),
            ..base.clone()
        };
        let pdf = generate_qr_bill_pdf_with_date(&donnees, &corps, &fr_taux, date)
            .expect("PDF 85-11 rendu");
        let chemin = dossier.join(format!("{nom}.pdf"));
        std::fs::write(&chemin, pdf).expect("PDF écrit");
        println!("{}", chemin.display());
    }
    for (nom, corps) in pieces_85_8a2() {
        let r = corps.reminder.clone().expect("un rappel");
        let donnees = QrBillData {
            amount: Some(r.amount_due + r.fees),
            unstructured_message: Some(format!("Rappel 1 de la facture {}", corps.invoice_number)),
            ..base.clone()
        };
        let Ok(pdf) = generate_qr_bill_pdf_with_date(&donnees, &corps, &fr_taux, date) else {
            continue;
        };
        let chemin = dossier.join(format!("{nom}.pdf"));
        std::fs::write(&chemin, pdf).expect("PDF écrit");
        println!("{}", chemin.display());
    }
    for (langue, ftl) in LANGUES {
        let i18n = QrBillI18n::depuis_ftl(ftl);
        for fixture in fixtures() {
            let pdf = generate_qr_bill_pdf_with_date(&fixture.donnees, &facture(), &i18n, date)
                .expect("PDF rendu");
            let chemin = dossier.join(format!("{}-{langue}.pdf", fixture.nom));
            std::fs::write(&chemin, pdf).expect("PDF écrit");
            println!("{}", chemin.display());
        }
    }
}
