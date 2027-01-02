//! Le détail d'une écriture CAMT.053 (`<NtryDtls><TxDtls>`) : montants, contrepartie,
//! dates. XML inventé, comme les noms et les IBAN.

use kesh_import::camt053::{lignes_de_la_0330, parse_legacy_0173};
use kesh_import::{CamtError, ImportedTransaction, parse_camt053};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

const TITULAIRE: &str = "CH4431999123000889012";
const TIERS: &str = "CH9300762011623852957";

/// Un relevé d'une écriture : `ntry` se place après la date de comptabilisation.
fn releve(montant: &str, sens: &str, date: &str, ntry: &str) -> Vec<u8> {
    format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<Document xmlns="urn:iso:std:iso:20022:tech:xsd:camt.053.001.04"><BkToCstmrStmt><Stmt>
<Id>S-1</Id>
<FrToDt><FrDtTm>2026-10-01T00:00:00</FrDtTm><ToDtTm>2026-10-31T23:59:59</ToDtTm></FrToDt>
<Acct><Id><IBAN>{TITULAIRE}</IBAN></Id><Ccy>CHF</Ccy></Acct>
<Ntry><Amt Ccy="CHF">{montant}</Amt><CdtDbtInd>{sens}</CdtDbtInd>
<BookgDt><Dt>{date}</Dt></BookgDt>{ntry}</Ntry>
</Stmt></BkToCstmrStmt></Document>"#
    )
    .into_bytes()
}

/// Les transactions, identiques en montant à celles de la relecture héritée : `kesh-api`
/// refuse un relevé dont les deux lectures n'ont pas les mêmes lignes.
fn lire(xml: &[u8]) -> Vec<ImportedTransaction> {
    let txs = parse_camt053(xml).expect("lecture").remove(0).transactions;
    let heritees = parse_legacy_0173(xml)
        .expect("relecture")
        .remove(0)
        .transactions;
    let montants = |t: &[ImportedTransaction]| t.iter().map(|t| t.amount).collect::<Vec<Decimal>>();
    assert_eq!(montants(&txs), montants(&heritees), "les deux lectures");
    txs
}

fn montants(txs: &[ImportedTransaction]) -> Vec<Decimal> {
    txs.iter().map(|t| t.amount).collect()
}

/// Seules les parties de `<RltdPties>` nomment la contrepartie : un nom placé ailleurs,
/// dans l'extension d'une banque par exemple, ne la remplace pas.
#[test]
fn un_nom_hors_des_parties_liees_ne_nomme_pas_la_contrepartie() {
    for nom in ["<Nm>Extension</Nm>", "<Pty><Nm>Extension</Nm></Pty>"] {
        let ailleurs = format!(
            "<SplmtryData><Envlp><Cdtr>{nom}</Cdtr><Dbtr>{nom}</Dbtr></Envlp></SplmtryData>"
        );
        let contrepartie = |parties: &str| {
            let detail = format!("<NtryDtls><TxDtls>{parties}{ailleurs}</TxDtls></NtryDtls>");
            let xml = releve("20.00", "DBIT", "2026-10-05", &detail);
            lire(&xml).remove(0).counterparty_name
        };
        let parties = "<RltdPties><Cdtr><Nm>Fournisseur Exemple</Nm></Cdtr></RltdPties>";
        assert_eq!(
            contrepartie(parties).as_deref(),
            Some("Fournisseur Exemple")
        );
        assert_eq!(contrepartie(""), None);
    }
}

/// Un versement groupé dont les détails ne portent aucun montant comptait autant de fois
/// son total que de détails (300 × 3 = 900).
#[test]
fn un_groupe_sans_montant_de_detail_donne_une_seule_ligne_au_total() {
    let detail = |n: u8| {
        format!(
            "<TxDtls><Refs><EndToEndId>E-{n}</EndToEndId></Refs><RmtInf><Ustrd>Ordre {n}</Ustrd></RmtInf></TxDtls>"
        )
    };
    let details = [1, 2, 3].map(detail).concat();
    let txs = lire(&releve(
        "300.00",
        "DBIT",
        "2026-10-05",
        &format!(
            "<AcctSvcrRef>LOT-1</AcctSvcrRef><NtryDtls>{details}</NtryDtls><AddtlNtryInf>Ordre groupé</AddtlNtryInf>"
        ),
    ));
    assert_eq!(montants(&txs), vec![dec!(-300.00)]);
    assert_eq!(
        txs[0].details,
        "Ordre groupé : E-1, Ordre 1 ; E-2, Ordre 2 ; E-3, Ordre 3"
    );
    assert_eq!(txs[0].transaction_id.as_deref(), Some("LOT-1"));
    assert_eq!(txs[0].end_to_end_id, None, "aucun détail ne vaut pour tous");

    // Sans texte au niveau de l'écriture, ceux des détails.
    let txs = lire(&releve(
        "300.00",
        "DBIT",
        "2026-10-05",
        &format!("<NtryDtls>{details}</NtryDtls>"),
    ));
    assert_eq!(txs[0].details, "E-1, Ordre 1 ; E-2, Ordre 2 ; E-3, Ordre 3");
}

/// Les montants des détails se lisent aussi dans `AmtDtls/TxAmt`, si leur somme est
/// celle de l'écriture.
#[test]
fn un_groupe_se_detaille_par_tx_amt_si_la_somme_est_juste() {
    let detail = |m: &str| {
        format!("<TxDtls><AmtDtls><TxAmt><Amt Ccy=\"CHF\">{m}</Amt></TxAmt></AmtDtls></TxDtls>")
    };
    let juste = format!(
        "<NtryDtls>{}{}</NtryDtls>",
        detail("100.00"),
        detail("200.00")
    );
    let txs = lire(&releve("300.00", "CRDT", "2026-10-05", &juste));
    assert_eq!(montants(&txs), vec![dec!(100.00), dec!(200.00)]);

    let fausse = format!(
        "<NtryDtls>{}{}</NtryDtls>",
        detail("100.00"),
        detail("150.00")
    );
    let txs = lire(&releve("300.00", "CRDT", "2026-10-05", &fausse));
    assert_eq!(montants(&txs), vec![dec!(300.00)]);
}

/// Un détail en devise étrangère entrait avec son montant d'origine : 56 EUR au lieu des
/// 54.20 CHF débités.
#[test]
fn un_detail_en_devise_etrangere_prend_le_montant_de_l_ecriture() {
    let txs = lire(&releve(
        "54.20",
        "DBIT",
        "2026-10-05",
        r#"<NtryDtls><TxDtls><Amt Ccy="EUR">56.00</Amt><CdtDbtInd>DBIT</CdtDbtInd></TxDtls></NtryDtls>"#,
    ));
    assert_eq!(montants(&txs), vec![dec!(-54.20)]);
    assert_eq!(txs[0].currency, "CHF");
    assert_eq!(txs[0].details, "(56.00 EUR)", "le montant d'origine se lit");

    let txs = lire(&releve(
        "54.20",
        "DBIT",
        "2026-10-05",
        r#"<NtryDtls><TxDtls><Amt Ccy="EUR">30.00</Amt></TxDtls><TxDtls><Amt Ccy="EUR">26.00</Amt></TxDtls></NtryDtls>"#,
    ));
    assert_eq!(montants(&txs), vec![dec!(-54.20)]);
}

/// Des frais retenus : la ligne a le montant reçu, et le libellé dit celui qui a été
/// envoyé. Le même montant ne se répète pas.
#[test]
fn un_montant_d_origine_different_se_lit_au_libelle() {
    for (recu, devise, motif, attendu) in [
        ("98.00", r#" Ccy="CHF""#, "", "(100.00 CHF)"),
        ("98.00", "", "Facture 7", "Facture 7 (100.00 CHF)"),
        ("100.00", r#" Ccy="CHF""#, "Facture 7", "Facture 7"),
    ] {
        let suite = format!(
            "<NtryDtls><TxDtls><Amt{devise}>100.00</Amt><RmtInf><Ustrd>{motif}</Ustrd></RmtInf></TxDtls></NtryDtls>"
        );
        let txs = lire(&releve(recu, "CRDT", "2026-10-05", &suite));
        assert_eq!(montants(&txs), vec![recu.parse().unwrap()]);
        assert_eq!(txs[0].details, attendu);
    }
}

/// La banque nomme souvent les deux parties : la contrepartie d'un crédit est le
/// débiteur, celle d'un débit le créancier, jamais le titulaire du compte.
#[test]
fn la_contrepartie_est_l_autre_partie_et_non_le_titulaire() {
    let parties = |debiteur: &str, creancier: &str| {
        format!(
            "<NtryDtls><TxDtls><RltdPties>{debiteur}{creancier}</RltdPties></TxDtls></NtryDtls>"
        )
    };
    let partie = |balise: &str, nom: &str, iban: &str| {
        format!(
            "<{balise}><Nm>{nom}</Nm></{balise}><{balise}Acct><Id><IBAN>{iban}</IBAN></Id></{balise}Acct>"
        )
    };

    let credit = parties(
        &partie("Dbtr", "Client Exemple", TIERS),
        &partie("Cdtr", "Titulaire", TITULAIRE),
    );
    let tx = lire(&releve("10.00", "CRDT", "2026-10-05", &credit)).remove(0);
    assert_eq!(tx.counterparty_name.as_deref(), Some("Client Exemple"));
    assert_eq!(tx.counterparty_iban.as_deref(), Some(TIERS));

    // Le débiteur sans compte : celui du titulaire ne se prend pas à sa place.
    let sans_compte = parties(
        "<Dbtr><Nm>Client Exemple</Nm></Dbtr>",
        &partie("Cdtr", "Titulaire", TITULAIRE),
    );
    let tx = lire(&releve("10.00", "CRDT", "2026-10-05", &sans_compte)).remove(0);
    assert_eq!(tx.counterparty_name.as_deref(), Some("Client Exemple"));
    assert_eq!(tx.counterparty_iban, None);

    // Un débit : le créancier, quel que soit l'ordre des balises.
    let debit = parties(
        &partie("Cdtr", "Fournisseur Exemple", TIERS),
        &partie("Dbtr", "Titulaire", TITULAIRE),
    );
    let tx = lire(&releve("10.00", "DBIT", "2026-10-05", &debit)).remove(0);
    assert_eq!(tx.counterparty_name.as_deref(), Some("Fournisseur Exemple"));
    assert_eq!(tx.counterparty_iban.as_deref(), Some(TIERS));

    // Une seule partie nommée : elle se garde, comme avant (un paiement retourné).
    let seule = parties("", &partie("Cdtr", "Fournisseur Exemple", TIERS));
    let tx = lire(&releve("10.00", "CRDT", "2026-10-05", &seule)).remove(0);
    assert_eq!(tx.counterparty_name.as_deref(), Some("Fournisseur Exemple"));
}

/// Une date XML peut porter son fuseau : elle refusait tout le relevé.
#[test]
fn une_date_avec_fuseau_se_lit() {
    for date in ["2026-10-05+02:00", "2026-10-05Z", "2026-10-05-01:00"] {
        let tx = lire(&releve("10.00", "CRDT", date, "")).remove(0);
        assert_eq!(tx.booking_date.to_string(), "2026-10-05", "{date}");
    }
    for date in [
        "2026-10-05 +02:00",
        "2026-10-05+2",
        "2026-10-05x",
        "2026-10-055",
    ] {
        assert!(
            parse_camt053(&releve("10.00", "CRDT", date, "")).is_err(),
            "{date}"
        );
    }
}

/// La somme des lignes est toujours le montant de l'écriture : des détails dont les
/// montants n'y mènent pas n'en font qu'une, qui garde leurs noms et leurs références.
#[test]
fn des_details_dont_la_somme_est_fausse_donnent_une_ligne_au_total() {
    let detail = |n: u8, montant: &str| {
        format!(
            r#"<TxDtls><Refs><EndToEndId>E-{n}</EndToEndId></Refs><Amt Ccy="CHF">{montant}</Amt><RltdPties><Dbtr><Nm>Client {n}</Nm></Dbtr></RltdPties></TxDtls>"#
        )
    };
    let groupe = |a: &str, b: &str| {
        let details = [detail(1, a), detail(2, b)].concat();
        releve(
            "195.00",
            "CRDT",
            "2026-10-05",
            &format!("<NtryDtls>{details}</NtryDtls>"),
        )
    };
    let fausse = groupe("100.00", "100.00");
    let txs = lire(&fausse);
    assert_eq!(montants(&txs), vec![dec!(195.00)]);
    assert_eq!(
        txs[0].details,
        "Client 1, E-1, 100.00 CHF ; Client 2, E-2, 100.00 CHF"
    );
    assert_eq!(
        montants(&lire(&groupe("100.00", "95.00"))),
        vec![dec!(100.00), dec!(95.00)]
    );

    // Ce que la 0.33.0 en enregistrait : une lecture, deux lignes.
    let anciennes = lignes_de_la_0330(&fausse)
        .unwrap()
        .remove(0)
        .remove(0)
        .lectures;
    assert_eq!(anciennes.len(), 1);
    assert_eq!(montants(&anciennes[0]), vec![dec!(100.00), dec!(100.00)]);
    assert_eq!(anciennes[0][1].end_to_end_id.as_deref(), Some("E-2"));
}

/// Sans signe à l'écriture, les détails font foi si leur somme est juste ; des sens
/// mêlés et une somme fausse ne donnent aucun montant juste : refus.
#[test]
fn une_ecriture_sans_signe_suit_ses_details_ou_se_refuse() {
    let xml = |m1: &str, m2: &str| {
        let detail = |m: &str, sens: &str| {
            format!(r#"<TxDtls><Amt Ccy="CHF">{m}</Amt><CdtDbtInd>{sens}</CdtDbtInd></TxDtls>"#)
        };
        let details = [detail(m1, "DBIT"), detail(m2, "CRDT")].concat();
        let avec = releve(
            "70.00",
            "DBIT",
            "2026-10-05",
            &format!("<NtryDtls>{details}</NtryDtls>"),
        );
        String::from_utf8(avec)
            .unwrap()
            .replacen("<CdtDbtInd>DBIT</CdtDbtInd>", "", 1)
            .into_bytes()
    };
    let txs = lire(&xml("100.00", "30.00"));
    assert_eq!(montants(&txs), vec![dec!(-100.00), dec!(30.00)]);
    // 70.00 au brut : 50.00 payés et 20.00 reçus.
    let txs = lire(&xml("50.00", "20.00"));
    assert_eq!(montants(&txs), vec![dec!(-50.00), dec!(20.00)]);
    assert!(parse_camt053(&xml("100.00", "20.00")).is_err());
}

/// Un seul détail pour un lot qui en annonce trois : la ligne est celle du lot, non
/// celle du premier payeur.
#[test]
fn un_lot_au_detail_incomplet_reste_une_ligne_du_lot() {
    let txs = lire(&releve(
        "300.00",
        "CRDT",
        "2026-10-05",
        r#"<AcctSvcrRef>LOT-1</AcctSvcrRef><NtryDtls><Btch><NbOfTxs>3</NbOfTxs></Btch><TxDtls><Refs><EndToEndId>E-1</EndToEndId></Refs><Amt Ccy="CHF">100.00</Amt></TxDtls></NtryDtls>"#,
    ));
    assert_eq!(montants(&txs), vec![dec!(300.00)]);
    assert_eq!(txs[0].end_to_end_id, None);
    assert_eq!(txs[0].details, "E-1, 100.00 CHF");

    // Le détail porte tout le montant : sa référence reste celle de la ligne.
    let txs = lire(&releve(
        "300.00",
        "CRDT",
        "2026-10-05",
        r#"<NtryDtls><Btch><NbOfTxs>3</NbOfTxs></Btch><TxDtls><Refs><EndToEndId>E-1</EndToEndId></Refs><Amt Ccy="CHF">300.00</Amt></TxDtls></NtryDtls>"#,
    ));
    assert_eq!(montants(&txs), vec![dec!(300.00)]);
    assert_eq!(txs[0].end_to_end_id.as_deref(), Some("E-1"));
}

/// La version 001.08 porte les mêmes détails, le nom des parties sous `Pty`.
#[test]
fn la_001_08_lit_les_details_les_extournes_et_les_lots() {
    let lire_08 = |montant: &str, ntry: &str| {
        let xml = String::from_utf8(releve(montant, "CRDT", "2026-10-05", ntry)).unwrap();
        lire(xml.replace("camt.053.001.04", "camt.053.001.08").as_bytes())
    };
    let detail = |n: u8, montant: &str| {
        format!(
            r#"<TxDtls><Amt Ccy="CHF">{montant}</Amt><RltdPties><Dbtr><Pty><Nm>Client {n}</Nm></Pty></Dbtr><Cdtr><Pty><Nm>Autre {n}</Nm></Pty></Cdtr></RltdPties></TxDtls>"#
        )
    };
    let groupe = format!(
        "<NtryDtls>{}{}</NtryDtls>",
        detail(1, "100.00"),
        detail(2, "95.00")
    );
    let txs = lire_08("195.00", &groupe);
    assert_eq!(montants(&txs), vec![dec!(100.00), dec!(95.00)]);
    assert_eq!(txs[1].counterparty_name.as_deref(), Some("Client 2"));
    let txs = lire_08("190.00", &groupe);
    assert_eq!(montants(&txs), vec![dec!(190.00)]);
    assert!(txs[0].details.contains("Client 2, 95.00 CHF"));

    let extourne = format!(
        "<RvslInd>true</RvslInd><NtryDtls>{}</NtryDtls>",
        detail(1, "10.00")
    );
    let txs = lire_08("10.00", &extourne);
    assert_eq!(txs[0].counterparty_name.as_deref(), Some("Autre 1"));

    let lot = format!(
        "<NtryDtls><Btch><NbOfTxs>2</NbOfTxs></Btch>{}</NtryDtls>",
        detail(1, "10.00")
    );
    let txs = lire_08("30.00", &lot);
    assert_eq!(montants(&txs), vec![dec!(30.00)]);
    assert_eq!(txs[0].counterparty_name, None);
}

/// Une extourne porte le signe du mouvement réel et les parties de l'opération annulée :
/// l'argent d'un paiement annulé revient au titulaire, sa contrepartie reste le
/// fournisseur. Une partie seule qui est le titulaire n'est la contrepartie de rien.
#[test]
fn la_contrepartie_d_une_extourne_est_celle_de_l_operation_d_origine() {
    let parties = "<NtryDtls><TxDtls><RltdPties><Dbtr><Nm>Titulaire</Nm></Dbtr><Cdtr><Nm>Fournisseur Exemple</Nm></Cdtr></RltdPties></TxDtls></NtryDtls>";
    for (extourne, attendu) in [
        ("<RvslInd>true</RvslInd>", "Fournisseur Exemple"),
        ("<RvslInd>1</RvslInd>", "Fournisseur Exemple"),
        ("<RvslInd>0</RvslInd>", "Titulaire"),
        ("<RvslInd>false</RvslInd>", "Titulaire"),
    ] {
        let xml = releve(
            "80.00",
            "CRDT",
            "2026-10-05",
            &format!("{extourne}{parties}"),
        );
        let tx = lire(&xml).remove(0);
        assert_eq!(tx.amount, dec!(80.00), "le signe ne change pas");
        assert_eq!(tx.counterparty_name.as_deref(), Some(attendu));
    }

    let seul = format!(
        "<NtryDtls><TxDtls><RltdPties><Cdtr><Nm>Titulaire</Nm></Cdtr><CdtrAcct><Id><IBAN>{TITULAIRE}</IBAN></Id></CdtrAcct></RltdPties></TxDtls></NtryDtls>"
    );
    let tx = lire(&releve("80.00", "CRDT", "2026-10-05", &seul)).remove(0);
    assert_eq!(tx.counterparty_name, None);
    assert_eq!(tx.counterparty_iban, None);
}

/// Le libellé d'un groupe importé en une ligne garde le nom, toutes les références et la
/// communication de chaque détail ; au-delà de sa longueur, il dit combien en manquent.
#[test]
fn le_libelle_d_un_groupe_ne_perd_rien_en_silence() {
    let detail = |n: u32, motif: &str| {
        format!(
            "<TxDtls><Refs><EndToEndId>E-{n}</EndToEndId></Refs><RltdPties><Cdtr><Nm>Fournisseur {n}</Nm></Cdtr></RltdPties><RmtInf><Ustrd>{motif}</Ustrd><Strd><CdtrRefInf><Ref>R-{n}</Ref></CdtrRefInf></Strd></RmtInf></TxDtls>"
        )
    };
    let libelle = |details: String| {
        let ntry =
            format!("<NtryDtls>{details}</NtryDtls><AddtlNtryInf>Paiement groupé</AddtlNtryInf>");
        let mut txs = lire(&releve("300.00", "DBIT", "2026-10-05", &ntry));
        assert_eq!(montants(&txs), vec![dec!(-300.00)]);
        txs.remove(0).details
    };
    assert_eq!(
        libelle(detail(1, "Facture 11") + &detail(2, "Facture 12")),
        "Paiement groupé : Fournisseur 1, R-1, E-1, Facture 11 ; Fournisseur 2, R-2, E-2, Facture 12"
    );
    // Cent détails : des détails entiers, puis le nombre de ceux qui n'y sont pas.
    let long = libelle((1..=100).map(|n| detail(n, "Facture")).collect());
    let (cites, reste) = long.rsplit_once(" ; … (+").expect("la coupe se dit");
    let reste: usize = reste.trim_end_matches(')').parse().unwrap();
    assert!(cites.ends_with(", Facture"), "{cites}");
    assert_eq!(cites.matches("Fournisseur ").count() + reste, 100);
    assert!(reste > 0 && long.chars().count() <= 2000);
    // Un seul détail plus long que la place : coupé, et la coupe se voit.
    let un = libelle(detail(1, &"x".repeat(5000)) + &detail(2, "Facture"));
    assert!(un.ends_with("… (+1)") && un.chars().count() <= 2000);
}

/// Seule une écriture comptabilisée est une transaction : en attente, pour information
/// ou à venir, elle est écartée et montrée, dans les deux lectures.
#[test]
fn une_ecriture_non_comptabilisee_est_ecartee_et_montree() {
    let lu = |sts: &str, v08: bool| {
        let suite =
            format!("{sts}<AcctSvcrRef>B-1</AcctSvcrRef><AddtlNtryInf>Carte</AddtlNtryInf>");
        let mut xml = String::from_utf8(releve("30.00", "DBIT", "2026-10-05", &suite)).unwrap();
        if v08 {
            xml = xml.replace("053.001.04", "053.001.08");
        }
        assert_eq!(
            lire(xml.as_bytes()).len(),
            parse_camt053(xml.as_bytes()).unwrap()[0].transactions.len()
        );
        parse_camt053(xml.as_bytes()).unwrap().remove(0)
    };
    for (sts, v08) in [
        ("<Sts>PDNG</Sts>", false),
        ("<Sts>INFO</Sts>", false),
        ("<Sts><Cd>PDNG</Cd></Sts>", true),
        ("<Sts><Cd>INFO</Cd></Sts>", true),
        ("<Sts><Cd>FUTR</Cd></Sts>", true),
        ("<Sts><Prtry>Pending</Prtry></Sts>", true),
    ] {
        let s = lu(sts, v08);
        assert!(s.transactions.is_empty(), "{sts}");
        assert_eq!(s.set_aside.total, 1, "{sts}");
        let r = &s.set_aside.rows[0];
        assert_eq!((r.line, r.amount), (1, Some(dec!(-30.00))), "{sts}");
        assert!(sts.contains(&r.state), "{sts} : {}", r.state);
        assert_eq!(r.booking_date.unwrap().to_string(), "2026-10-05");
        assert_eq!(
            (r.details.as_str(), r.reference.as_deref()),
            ("Carte", Some("B-1"))
        );
    }
    // Comptabilisée, sans état, ou d'un état que Kesh ne connaît pas : comme avant.
    for (sts, v08) in [
        ("<Sts>BOOK</Sts>", false),
        ("", false),
        ("<Sts></Sts>", false),
        ("<Sts>AUTRE</Sts>", false),
        ("<Sts><Cd>BOOK</Cd></Sts>", true),
        ("<Sts><Prtry>AUTRE</Prtry></Sts>", true),
    ] {
        let s = lu(sts, v08);
        assert_eq!((s.transactions.len(), s.set_aside.total), (1, 0), "{sts}");
    }
}

/// Un groupe en attente est une écriture : il compte pour une, et montre ses détails.
/// Au-delà de cent lignes, la liste se dit coupée.
#[test]
fn un_groupe_en_attente_compte_pour_une_ecriture() {
    for (n, montrees, coupee) in [(3, 3, false), (100, 100, false), (101, 100, true)] {
        let details = r#"<TxDtls><Amt Ccy="CHF">1.00</Amt></TxDtls>"#.repeat(n);
        let suite = format!("<Sts>PDNG</Sts><NtryDtls>{details}</NtryDtls>");
        let xml = releve(&format!("{n}.00"), "DBIT", "2026-10-05", &suite);
        let aside = parse_camt053(&xml).unwrap().remove(0).set_aside;
        assert_eq!(aside.total, 1, "{n}");
        assert_eq!((aside.rows.len(), aside.truncated), (montrees, coupee));
        assert!(aside.rows.iter().all(|r| r.line == 1));
    }
}

/// Une écriture en attente n'a pas toujours de date de comptabilisation : elle faisait
/// refuser tout le relevé. Sa date de valeur la remplace à l'aperçu.
#[test]
fn une_ecriture_en_attente_sans_date_ne_refuse_pas_le_releve() {
    for (valeur, attendue) in [
        ("<ValDt><Dt>2026-10-07</Dt></ValDt>", Some("2026-10-07")),
        ("", None),
    ] {
        let xml = String::from_utf8(releve("30.00", "DBIT", "2026-10-05", "<Sts>PDNG</Sts>"))
            .unwrap()
            .replace("<BookgDt><Dt>2026-10-05</Dt></BookgDt>", valeur);
        let s = parse_camt053(xml.as_bytes()).expect("lecture").remove(0);
        assert!(s.transactions.is_empty());
        let date = s.set_aside.rows[0].booking_date.map(|d| d.to_string());
        assert_eq!(date.as_deref(), attendue);
    }
}

/// Un état écrit avec une lettre codée ou une section CDATA se lit pareil dans les
/// deux lectures : sinon leurs lignes différeraient, et `kesh-api`
/// refuserait tout le relevé.
#[test]
fn un_etat_en_lettre_codee_ou_cdata_se_lit_dans_les_deux_lectures() {
    for (etat, lu) in [
        ("Annul&#233;", "Annulé"),
        ("En &#97;ttente", "En attente"),
        ("<![CDATA[Storniert]]>", "Storniert"),
    ] {
        let sts = format!("<Sts><Prtry>{etat}</Prtry></Sts>");
        let xml = String::from_utf8(releve("30.00", "DBIT", "2026-10-05", &sts)).unwrap();
        let xml = xml.replace("053.001.04", "053.001.08");
        assert!(lire(xml.as_bytes()).is_empty(), "{etat}");
        let s = parse_camt053(xml.as_bytes()).unwrap().remove(0);
        assert_eq!(s.set_aside.rows[0].state, lu, "{etat}");
    }
}

/// `NOTPROVIDED` n'est pas un identifiant, quels que soient sa casse et ses blancs :
/// la même règle que `kesh-core`, qui reconnaît les doublons.
#[test]
fn notprovided_se_reconnait_quelle_que_soit_sa_casse() {
    for mention in ["NOTPROVIDED", "NotProvided", " notprovided "] {
        let detail = |id: &str| {
            format!(
                "<TxDtls><Refs><EndToEndId>{mention}</EndToEndId><AcctSvcrRef>{id}</AcctSvcrRef></Refs>\
                 <RmtInf><Ustrd>Motif {id}</Ustrd></RmtInf></TxDtls>"
            )
        };
        let lu = |sts: &str, details: &str| {
            let suite = format!("{sts}<NtryDtls>{details}</NtryDtls>");
            parse_camt053(&releve("30.00", "DBIT", "2026-10-05", &suite)).unwrap()[0].clone()
        };
        let attente = lu("<Sts>PDNG</Sts>", &detail("T-1"));
        let ligne = &attente.set_aside.rows[0];
        assert_eq!(ligne.reference.as_deref(), Some("T-1"), "{mention}");
        let groupe = lu("", &(detail("T-1") + &detail("T-2")));
        assert_eq!(
            groupe.transactions[0].details, "T-1, Motif T-1 ; T-2, Motif T-2",
            "{mention}"
        );
    }
}

/// Un paiement annulé : l'écriture rend l'argent, son détail garde le sens du paiement
/// d'origine. Le montant suit l'écriture, celle qui a touché le compte.
#[test]
fn un_paiement_annule_rend_l_argent_quel_que_soit_le_sens_du_detail() {
    for (sens, origine, attendu) in [
        ("CRDT", "DBIT", dec!(100.00)),
        ("DBIT", "CRDT", dec!(-100.00)),
    ] {
        let suite = format!(
            r#"<RvslInd>true</RvslInd><NtryDtls><TxDtls><Amt Ccy="CHF">100.00</Amt><CdtDbtInd>{origine}</CdtDbtInd></TxDtls></NtryDtls>"#
        );
        let txs = lire(&releve("100.00", sens, "2026-10-05", &suite));
        assert_eq!(montants(&txs), vec![attendu], "{sens}");
    }
}

/// Des montants dans une autre devise ne détaillent pas une écriture, même si leur
/// somme en égale le nombre.
#[test]
fn des_details_en_devise_etrangere_de_meme_somme_ne_detaillent_pas() {
    for (avant, apres) in [("", ""), ("<AmtDtls><TxAmt>", "</TxAmt></AmtDtls>")] {
        let detail =
            |m: &str| format!(r#"<TxDtls>{avant}<Amt Ccy="EUR">{m}</Amt>{apres}</TxDtls>"#);
        let suite = format!(
            "<NtryDtls>{}{}</NtryDtls>",
            detail("60.00"),
            detail("43.00")
        );
        let txs = lire(&releve("103.00", "DBIT", "2026-10-05", &suite));
        assert_eq!(montants(&txs), vec![dec!(-103.00)], "{avant}");
        assert_eq!(txs[0].currency, "CHF");
    }
}

/// Un lot de trois opérations au détail d'une seule : son montant ne vaut tout le lot
/// que dans la devise de l'écriture.
#[test]
fn un_detail_du_meme_nombre_en_devise_etrangere_ne_vaut_pas_tout_le_lot() {
    for (ccy, reference) in [("CHF", Some("E-1")), ("EUR", None)] {
        let suite = format!(
            r#"<NtryDtls><Btch><NbOfTxs>3</NbOfTxs></Btch><TxDtls><Refs><EndToEndId>E-1</EndToEndId></Refs><Amt Ccy="{ccy}">300.00</Amt></TxDtls></NtryDtls>"#
        );
        let txs = lire(&releve("300.00", "CRDT", "2026-10-05", &suite));
        assert_eq!(montants(&txs), vec![dec!(300.00)]);
        assert_eq!(txs[0].end_to_end_id.as_deref(), reference, "{ccy}");
    }
}

/// Plusieurs `NtryDtls` annoncent chacun leurs opérations : leur nombre s'additionne.
/// Le dernier seul en annoncerait une, et le lot prendrait le nom du seul payeur
/// détaillé.
#[test]
fn les_operations_annoncees_par_plusieurs_lots_s_additionnent() {
    let lot =
        |details: &str| format!("<NtryDtls><Btch><NbOfTxs>1</NbOfTxs></Btch>{details}</NtryDtls>");
    let detail =
        r#"<TxDtls><Refs><EndToEndId>E-1</EndToEndId></Refs><Amt Ccy="CHF">100.00</Amt></TxDtls>"#;
    let suite = lot(detail) + &lot("");
    let txs = lire(&releve("300.00", "CRDT", "2026-10-05", &suite));
    assert_eq!(montants(&txs), vec![dec!(300.00)]);
    assert_eq!(txs[0].end_to_end_id, None);
}

/// Le compte du titulaire désigne l'autre partie, même contre le sens de l'écriture : un
/// paiement retourné sans marque d'extourne garde le fournisseur.
#[test]
fn le_compte_du_titulaire_l_emporte_sur_le_sens() {
    let partie = |balise: &str, nom: &str, iban: &str| {
        format!(
            "<{balise}><Nm>{nom}</Nm></{balise}><{balise}Acct><Id><IBAN>{iban}</IBAN></Id></{balise}Acct>"
        )
    };
    for (sens, titulaire, autre) in [("CRDT", "Dbtr", "Cdtr"), ("DBIT", "Cdtr", "Dbtr")] {
        let suite = format!(
            "<NtryDtls><TxDtls><RltdPties>{}{}</RltdPties></TxDtls></NtryDtls>",
            partie(titulaire, "Titulaire", TITULAIRE),
            partie(autre, "Tiers Exemple", TIERS)
        );
        let xml = String::from_utf8(releve("10.00", sens, "2026-10-05", &suite)).unwrap();
        // La banque écrit parfois l'IBAN du relevé par groupes de quatre.
        for iban in [TITULAIRE, "ch44 3199 9123 0008 8901 2"] {
            let tx = lire(xml.replacen(TITULAIRE, iban, 1).as_bytes()).remove(0);
            assert_eq!(tx.counterparty_name.as_deref(), Some("Tiers Exemple"));
            assert_eq!(tx.counterparty_iban.as_deref(), Some(TIERS), "{sens}");
        }
    }
}

/// Sans signe à l'écriture ni montant aux détails, le signe qu'ils ont tous en commun ;
/// un seul contraire ou absent suffit à refuser.
#[test]
fn une_ecriture_sans_signe_dont_les_details_different_se_refuse() {
    let xml = |sens: [&str; 2]| {
        let details = sens.map(|s| format!("<TxDtls>{s}</TxDtls>")).concat();
        let suite = format!("<NtryDtls>{details}</NtryDtls>");
        String::from_utf8(releve("70.00", "DBIT", "2026-10-05", &suite))
            .unwrap()
            .replacen("<CdtDbtInd>DBIT</CdtDbtInd>", "", 1)
            .into_bytes()
    };
    let debit = "<CdtDbtInd>DBIT</CdtDbtInd>";
    let commun = lire(&xml([debit, debit]));
    assert_eq!(montants(&commun), vec![dec!(-70.00)]);
    for autre in ["<CdtDbtInd>CRDT</CdtDbtInd>", ""] {
        assert!(parse_camt053(&xml([debit, autre])).is_err(), "{autre}");
    }
}

/// Un groupe chiffré dont les détails vont dans les deux sens : chacun garde le sien, et
/// leur somme est le net de l'écriture.
#[test]
fn les_details_d_un_groupe_gardent_chacun_leur_sens() {
    let detail = |m: &str, sens: &str| {
        format!(r#"<TxDtls><Amt Ccy="CHF">{m}</Amt><CdtDbtInd>{sens}</CdtDbtInd></TxDtls>"#)
    };
    let suite = |a: &str, b: &str| format!("<NtryDtls>{a}{b}</NtryDtls>");
    let lot = suite(&detail("60.00", "CRDT"), &detail("40.00", "DBIT"));
    let txs = lire(&releve("20.00", "CRDT", "2026-10-05", &lot));
    assert_eq!(montants(&txs), vec![dec!(60.00), dec!(-40.00)]);

    // L'extourne d'un groupe : ses détails gardent le sens des paiements annulés, mais
    // l'argent revient. Une ligne, au montant de l'écriture.
    let annule = suite(&detail("60.00", "DBIT"), &detail("40.00", "DBIT"));
    let annule = format!("<RvslInd>true</RvslInd>{annule}");
    let txs = lire(&releve("100.00", "CRDT", "2026-10-05", &annule));
    assert_eq!(montants(&txs), vec![dec!(100.00)]);
}

/// Sans compte pour désigner le titulaire, le sens tranche : celui de l'écriture pour un
/// détail seul, même si le détail garde le sens du paiement annulé ; celui de chaque
/// détail pour un groupe.
#[test]
fn le_sens_qui_designe_la_contrepartie_est_celui_du_montant() {
    let detail = |m: &str, sens: &str| {
        format!(
            r#"<TxDtls><Amt Ccy="CHF">{m}</Amt><CdtDbtInd>{sens}</CdtDbtInd><RltdPties><Dbtr><Nm>Débiteur</Nm></Dbtr><Cdtr><Nm>Créancier</Nm></Cdtr></RltdPties></TxDtls>"#
        )
    };
    let noms = |montant: &str, suite: &str| -> Vec<Option<String>> {
        let txs = lire(&releve(montant, "CRDT", "2026-10-05", suite));
        txs.into_iter().map(|t| t.counterparty_name).collect()
    };
    let annule = detail("80.00", "DBIT");
    let annule = format!("<RvslInd>true</RvslInd><NtryDtls>{annule}</NtryDtls>");
    assert_eq!(noms("80.00", &annule), [Some("Créancier".into())]);
    let groupe = [detail("60.00", "CRDT"), detail("40.00", "DBIT")].concat();
    let groupe = format!("<NtryDtls>{groupe}</NtryDtls>");
    let attendu = ["Débiteur", "Créancier"].map(|n| Some(n.to_string()));
    assert_eq!(noms("20.00", &groupe), attendu);
}

/// Un groupe réduit à son total se dit tel, et dit si son libellé cite tout.
#[test]
fn un_groupe_dit_si_son_libelle_est_coupe() {
    use kesh_import::camt053::Groupe;
    for (n, attendu) in [(1, Groupe::Non), (2, Groupe::Entier), (500, Groupe::Coupe)] {
        let details: String = (0..n)
            .map(|i| format!("<TxDtls><Refs><EndToEndId>E-{i}</EndToEndId></Refs></TxDtls>"))
            .collect();
        let suite = format!("<NtryDtls>{details}</NtryDtls>");
        let xml = releve("500.00", "DBIT", "2026-10-05", &suite);
        let lignes = lignes_de_la_0330(&xml).unwrap().remove(0);
        assert_eq!((lignes.len(), lignes[0].groupe), (1, attendu), "{n}");
    }
    // Un détail sans aucun texte n'est pas cité ; un premier détail trop long se coupe.
    let long = format!(
        "<TxDtls><RmtInf><Ustrd>{}</Ustrd></RmtInf></TxDtls>",
        "x".repeat(3000)
    );
    let vide = "<TxDtls></TxDtls>";
    let cite = "<TxDtls><Refs><EndToEndId>E-1</EndToEndId></Refs></TxDtls>";
    for details in [vide.repeat(2), format!("{cite}{vide}"), long.repeat(2)] {
        let suite = format!("<NtryDtls>{details}</NtryDtls>");
        let xml = releve("500.00", "DBIT", "2026-10-05", &suite);
        let lignes = lignes_de_la_0330(&xml).unwrap().remove(0);
        assert_eq!(lignes[0].groupe, Groupe::Coupe, "{suite:.80}");
    }
}

/// Un montant que la base ne sait pas tenir (`DECIMAL(18,2)`) est refusé par son nom.
#[test]
fn un_montant_hors_plage_est_refuse() {
    let lu = |m: &str| parse_camt053(&releve(m, "DBIT", "2026-10-05", ""));
    assert!(lu("9999999999999999.99").is_ok());
    // Arrondi au centime, comme la base le fait.
    assert!(lu("9999999999999999.994").is_ok());
    for m in [
        "9999999999999999.995",
        "10000000000000000",
        "79228162514264337593543950335",
    ] {
        assert_eq!(lu(m), Err(CamtError::InvalidAmount(format!("-{m}"))));
    }
}

/// Le texte de l'écriture va à chacun de ses détails : entier s'il suit la norme, coupé
/// à sa part au-delà.
#[test]
fn le_texte_de_l_ecriture_va_a_chaque_detail() {
    let lus = |texte: &str, n: usize| {
        let details = r#"<TxDtls><Amt Ccy="CHF">1.00</Amt></TxDtls>"#.repeat(n);
        let suite = format!("<NtryDtls>{details}</NtryDtls><AddtlNtryInf>{texte}</AddtlNtryInf>");
        lire(&releve(&format!("{n}.00"), "DBIT", "2026-10-05", &suite))
    };
    let norme = "é".repeat(500);
    let txs = lus(&norme, 2000);
    assert_eq!(txs.len(), 2000);
    assert!(txs.iter().all(|t| t.details == norme));
    let long = "é".repeat(40_000);
    assert_eq!(lus(&long, 1)[0].details.len(), 65_534);
    assert!(lus(&long, 2000).iter().all(|t| t.details.len() == 2_000));
}

/// Un fichier compte au plus 20 000 lignes : chaque détail en est une, une écriture sans
/// détail aussi, comptabilisée ou non. Les trois lectures appliquent la même règle.
#[test]
fn un_releve_compte_au_plus_20_000_lignes() {
    use kesh_import::camt053::MAX_CAMT_LINES;
    assert_eq!(MAX_CAMT_LINES, 20_000);
    let detail = "<TxDtls><Amt>1.00</Amt></TxDtls>";
    let ecriture = |montant: usize, suite: &str| {
        format!(
            r#"</Ntry><Ntry><Amt Ccy="CHF">{montant}.00</Amt><CdtDbtInd>CRDT</CdtDbtInd><BookgDt><Dt>2026-10-05</Dt></BookgDt>{suite}"#
        )
    };
    let groupe = |n: usize, etat: &str| {
        ecriture(
            n,
            &format!("{etat}<NtryDtls>{}</NtryDtls>", detail.repeat(n)),
        )
    };
    // La première écriture, que pose `releve`, compte pour une ligne.
    let cas = [
        ("écritures sans détail", ecriture(1, "").repeat(19_999)),
        ("détails d'une écriture", groupe(19_999, "")),
        ("écritures écartées", groupe(19_999, "<Sts>PDNG</Sts>")),
        (
            "mélange",
            [
                ecriture(1, "").repeat(9_000),
                groupe(1, ""),
                groupe(5_000, ""),
                ecriture(1, "<Sts>INFO</Sts>").repeat(998),
                groupe(5_000, "<Sts>PDNG</Sts>"),
            ]
            .concat(),
        ),
    ];
    let trop = Some(CamtError::TooManyLines(20_000));
    for (nom, suite) in cas {
        let juste = releve("1.00", "CRDT", "2026-10-05", &suite);
        assert!(parse_camt053(&juste).is_ok(), "{nom}");
        assert!(parse_legacy_0173(&juste).is_ok(), "{nom}");
        assert!(lignes_de_la_0330(&juste).is_ok(), "{nom}");
        let suite = suite + &ecriture(1, "");
        let une_de_trop = releve("1.00", "CRDT", "2026-10-05", &suite);
        assert_eq!(parse_camt053(&une_de_trop).err(), trop, "{nom}");
        assert_eq!(parse_legacy_0173(&une_de_trop).err(), trop, "{nom}");
        assert_eq!(lignes_de_la_0330(&une_de_trop).err(), trop, "{nom}");
    }
}

/// Le maximum vaut pour le fichier : les lignes de ses relevés s'additionnent.
#[test]
fn les_lignes_de_tous_les_releves_du_fichier_se_comptent_ensemble() {
    let fichier = |premier: usize, second: usize| {
        let un = |n: usize| {
            let details = "<TxDtls><Amt>1.00</Amt></TxDtls>".repeat(n);
            let groupe = format!("<NtryDtls>{details}</NtryDtls>");
            let xml = releve(&format!("{n}.00"), "CRDT", "2026-10-05", &groupe);
            String::from_utf8(xml).unwrap()
        };
        let second = un(second);
        let debut = second.find("<Stmt>").unwrap();
        un(premier).replace("</Stmt></BkToCstmrStmt></Document>", "</Stmt>") + &second[debut..]
    };
    let juste = parse_camt053(fichier(10_000, 10_000).as_bytes()).unwrap();
    assert_eq!(juste.len(), 2);
    assert!(juste.iter().all(|s| s.transactions.len() == 10_000));
    let de_trop = fichier(10_000, 10_001);
    let trop = Some(CamtError::TooManyLines(20_000));
    assert_eq!(parse_camt053(de_trop.as_bytes()).err(), trop);
    assert_eq!(parse_legacy_0173(de_trop.as_bytes()).err(), trop);
    assert_eq!(lignes_de_la_0330(de_trop.as_bytes()).err(), trop);
}

/// L'état d'une écriture écartée se lit en entier, et se montre sur 255 octets au plus.
#[test]
fn l_etat_montre_tient_en_255_octets() {
    let ecartees = |etat: &str| {
        let detail = r#"<TxDtls><Amt Ccy="CHF">1.00</Amt></TxDtls>"#;
        let suite = format!("<Sts>{etat}</Sts><NtryDtls>{}</NtryDtls>", detail.repeat(3));
        let xml = releve("3.00", "CRDT", "2026-10-05", &suite);
        let releve = parse_camt053(&xml).expect("lecture").remove(0);
        assert!(releve.transactions.is_empty(), "l'écriture reste écartée");
        assert_eq!(releve.set_aside.rows.len(), 3);
        releve.set_aside.rows
    };
    // Une espace insécable tient deux octets : la coupe tombe entre deux caractères.
    let long = format!("en{}attente", "\u{a0}".repeat(300));
    for ligne in ecartees(&long) {
        assert_eq!(ligne.state, long[..254]);
    }
    for ligne in ecartees("en attente") {
        assert_eq!(ligne.state, "en attente");
    }
}

/// La lecture s'arrête à la ligne de trop : la suite du fichier, ici mal formée, n'est
/// pas lue.
#[test]
fn la_lecture_s_arrete_a_la_ligne_de_trop() {
    let lu = |n: usize| {
        let details = "<TxDtls><Amt>1.00</Amt></TxDtls>".repeat(n);
        let suite = format!("<NtryDtls>{details}</Faux>");
        parse_camt053(&releve("1.00", "CRDT", "2026-10-05", &suite))
    };
    assert!(matches!(lu(20_000), Err(CamtError::MalformedXml(_))));
    assert_eq!(lu(20_001), Err(CamtError::TooManyLines(20_000)));
}

/// Le texte d'une écriture de plusieurs détails va à chacun sur 2000 octets au plus,
/// quels que soient le nombre des détails et celui des écritures. Un texte conforme à la
/// norme, 500 caractères, n'est jamais coupé, même à quatre octets par caractère.
#[test]
fn le_texte_de_plusieurs_ecritures_tient_sa_limite() {
    let releve_de = |texte: &str, n: usize| {
        let details = r#"<TxDtls><Amt Ccy="CHF">1.00</Amt></TxDtls>"#.repeat(n);
        let suite = format!("<NtryDtls>{details}</NtryDtls><AddtlNtryInf>{texte}</AddtlNtryInf>");
        let autre = format!(
            r#"</Ntry><Ntry><Amt Ccy="CHF">{n}.00</Amt><CdtDbtInd>DBIT</CdtDbtInd><BookgDt><Dt>2026-10-06</Dt></BookgDt>{suite}"#
        );
        let trois = format!("{suite}{autre}{autre}");
        lire(&releve(&format!("{n}.00"), "DBIT", "2026-10-05", &trois))
    };
    let long = "é".repeat(30_000);
    for n in [2, 16, 45, 524] {
        let txs = releve_de(&long, n);
        assert_eq!(txs.len(), 3 * n);
        assert!(txs.iter().all(|t| t.details == long[..2_000]), "{n}");
    }
    for norme in ["é".repeat(500), "𝄞".repeat(500), "Café à 5 €".repeat(50)] {
        assert_eq!(norme.chars().count(), 500);
        for n in [1, 2, 45, 524, 2000] {
            let txs = releve_de(&norme, n);
            assert!(txs.iter().all(|t| t.details == norme), "{n}");
        }
    }
}
