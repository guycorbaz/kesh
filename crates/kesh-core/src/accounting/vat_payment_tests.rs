//! Tests du paiement d'un décompte de TVA (Story tva4b-3 ; T5 à T8 et T19 de la
//! fiche). Fixtures fictives : références calculées par `98 − reste`, montants
//! et dates inventés.

use std::collections::HashMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;
use crate::accounting::vat_codes::VatMethod;
use crate::accounting::vat_form::{EntreeFormulaire, PeriodeCalendaire, calculer_formulaire};
use crate::accounting::vat_returns::{EnteteFige, InstantaneDecompte, instantane_du_formulaire};
use crate::accounting::vat_settings::{
    Inscription, ReglageAnnee, VatConsideration, VatPeriodicity,
};
use crate::types::CreditorReference;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

/// Un instantané vide du premier trimestre 2026, ses totaux posés à `payable`
/// (exact) et `arrondi` (`payable_rounded`).
fn instantane(payable: Decimal, arrondi: Decimal) -> InstantaneDecompte {
    let e = EntreeFormulaire {
        reglage: ReglageAnnee {
            year: 2026,
            method: VatMethod::Effective,
            periodicity: VatPeriodicity::Quarterly,
            consideration: VatConsideration::Agreed,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
        periode: PeriodeCalendaire {
            numero: 1,
            du: d(2026, 1, 1),
            au: d(2026, 3, 31),
        },
        inscriptions: vec![Inscription {
            id: None,
            du: d(2010, 1, 1),
            au: None,
        }],
        lignes: Vec::new(),
        codes: HashMap::new(),
        taux: HashMap::new(),
        historique_des_taux: Vec::new(),
        aujourd_hui: d(2027, 1, 1),
        activites: Default::default(),
        taux_nets: Default::default(),
    };
    let entete = EnteteFige {
        uid: "CHE-109.322.551".into(),
        organisation_name: "Société de fixture SA".into(),
        generation_time: 1_765_000_000,
        product_version: "0.0.0-test".into(),
        text280: None,
    };
    let mut i = instantane_du_formulaire(&calculer_formulaire(&e), &HashMap::new(), entete)
        .unwrap()
        .0;
    i.totals.payable = payable;
    i.totals.payable_rounded = arrondi;
    i
}

fn comparaison_initiale(calcule: Decimal) -> Comparaison {
    montant_de_comparaison(
        VatReturnKind::Initial,
        &instantane(calcule, calcule),
        None,
        None,
    )
    .unwrap()
}

// ---------------------------------------------------------------------------
// Le montant saisi (AC-5 (3))
// ---------------------------------------------------------------------------

#[test]
fn le_montant_saisi_selon_sa_grammaire() {
    for (texte, attendu) in [
        ("1234.55", dec!(1234.55)),
        ("  -80.5 ", dec!(-80.5)),
        ("007.5", dec!(7.5)),
        ("1.2300", dec!(1.23)),
        ("0", Decimal::ZERO),
        ("999999999999999.99", dec!(999999999999999.99)),
    ] {
        assert_eq!(lire_montant_du(texte), Ok(attendu), "{texte}");
    }
    let zero = lire_montant_du("-0").unwrap();
    assert!(zero.is_zero() && !zero.is_sign_negative(), "-0 sans signe");
    assert_eq!(zero.to_string(), "0");
    for texte in [
        "1.", ".5", "-", "", "1,5", "+5", "1 5", "1e15", "abc", "--5",
    ] {
        assert_eq!(
            lire_montant_du(texte),
            Err(MotifMontantDu::Invalide),
            "{texte}"
        );
    }
    assert_eq!(lire_montant_du("1.234"), Err(MotifMontantDu::Echelle));
    for texte in ["1000000000000000", "-1000000000000000"] {
        assert_eq!(
            lire_montant_du(texte),
            Err(MotifMontantDu::TropGrand),
            "{texte}"
        );
    }
    assert_eq!(
        lire_montant_du("0001000000000000000.5"),
        Err(MotifMontantDu::TropGrand)
    );
}

// ---------------------------------------------------------------------------
// T5 — les montants d'un texte
// ---------------------------------------------------------------------------

#[test]
fn t5_montants_du_texte() {
    for (ligne, attendu) in [
        ("CHF 1'234.55", dec!(1234.55)),
        ("1’234.55", dec!(1234.55)),
        ("1\u{202F}234.55", dec!(1234.55)),
        ("1\u{00A0}234.55", dec!(1234.55)),
        ("1234.55", dec!(1234.55)),
        ("-80.00", dec!(80.00)),
        ("Total 12'345'678.90 CHF", dec!(12345678.90)),
    ] {
        assert_eq!(montants_du_texte(ligne), vec![attendu], "{ligne}");
    }
    for ligne in [
        "12.5",
        "1.234,55",
        "31.12.2026",
        "2026",
        "1'23.45",
        "1.2345",
    ] {
        assert!(montants_du_texte(ligne).is_empty(), "{ligne}");
    }
    assert_eq!(
        montants_du_texte("Montant 10.00 et 20,50"),
        vec![dec!(10.00), dec!(20.50)]
    );
    // Revue de code P1, L2 : l'espace ordinaire peut séparer un mot de son
    // nombre (« Page 3 », « Ziffer 2 ») ; le groupement rend aussi la lecture
    // nue du dernier groupe, pour que la proposition dise l'ambiguïté.
    assert_eq!(
        montants_du_texte("Page 3 100.00"),
        vec![dec!(3100.00), dec!(100.00)]
    );
    assert_eq!(
        montants_du_texte("1 234,55"),
        vec![dec!(1234.55), dec!(234.55)]
    );
    assert_eq!(
        montants_du_texte("Total 1 234 567.00"),
        vec![dec!(1234567.00), dec!(567.00)]
    );
    // Revue de code P2, L2 : un dernier groupe qui commence par 0 ne s'écrit
    // jamais comme montant nu (« 050.00 » serait « 50.00 ») : pas de queue.
    assert_eq!(montants_du_texte("Total 10 000.00"), vec![dec!(10000.00)]);
    assert_eq!(montants_du_texte("1 050.00"), vec![dec!(1050.00)]);
    assert_eq!(montants_du_texte("5 000.00"), vec![dec!(5000.00)]);
    // Revue de code P2, L4 : le blanc ordinaire, U+00A0 et U+202F, aux formes
    // du texte d'un PDF (le montant passe par `montants_du_texte`).
    assert_eq!(
        montants_du_texte("Montant CHF 1 234.55"),
        vec![dec!(1234.55), dec!(234.55)]
    );
    for blanc in ['\u{00A0}', '\u{202F}'] {
        assert_eq!(
            montants_du_texte(&format!("Montant CHF 1{blanc}234.55")),
            vec![dec!(1234.55)],
            "{blanc:?}"
        );
    }
}

#[test]
fn t8_espace_groupe_ambigu_sauf_egalite() {
    // « Ziffer 2 450.00 » : 2450.00 ou 450.00 — ambigus sans égalité au calcul…
    let page = format!("{REF_A}\nZiffer 2 450.00 CHF");
    let p = proposer(
        &[piece(1, None, &[&page])],
        &[],
        &comparaison_initiale(dec!(9)),
    );
    assert_eq!(p.montant.status, StatutProposition::Ambiguous);
    assert_eq!(p.montant.value, None);
    // …départagés par le calcul quand c'est le montant COMPLET qu'il égale…
    let p = proposer(
        &[piece(1, None, &[&page])],
        &[],
        &comparaison_initiale(dec!(2450)),
    );
    assert_eq!(p.montant.status, StatutProposition::Proposed);
    assert_eq!(p.montant.value, Some(dec!(2450.00)));
    // …mais pas quand il égale la seule queue (revue de code P2, L3) : la queue
    // serait proposée sans notice d'écart ; l'utilisateur choisit, les deux
    // lectures restent aux candidats.
    let p = proposer(
        &[piece(1, None, &[&page])],
        &[],
        &comparaison_initiale(dec!(450)),
    );
    assert_eq!(p.montant.status, StatutProposition::Ambiguous);
    assert_eq!(p.montant.value, None);
    assert!(!p.montant.matches_computed);
    let valeurs: Vec<Decimal> = p.montant.candidates.iter().map(|c| c.value).collect();
    assert_eq!(valeurs, vec![dec!(2450.00), dec!(450.00)]);
    // Une valeur lue aussi seule, sur une autre ligne, n'est pas qu'une queue.
    let page = format!("{REF_A}\nMontant 2 450.00\nTotal 450.00");
    let p = proposer(
        &[piece(1, None, &[&page])],
        &[],
        &comparaison_initiale(dec!(450)),
    );
    assert_eq!(p.montant.status, StatutProposition::Proposed);
    assert_eq!(p.montant.value, Some(dec!(450.00)));
}

// ---------------------------------------------------------------------------
// T6 — le montant de comparaison
// ---------------------------------------------------------------------------

#[test]
fn t6_initial_et_annual() {
    let c = comparaison_initiale(dec!(500));
    assert_eq!(c.basis, BaseDeComparaison::Return);
    assert_eq!(c.computed_amount_due, dec!(500));
    assert_eq!(c.period_total, None);
    assert_eq!(c.instalments_paid, None);
    assert_eq!(
        comparaison_initiale(dec!(-510)).computed_amount_due,
        dec!(-510)
    );
    // L'arrondi de l'instantané compte : `payable_rounded`, non `payable`.
    let c = montant_de_comparaison(
        VatReturnKind::Initial,
        &instantane(dec!(64.83), dec!(64.85)),
        None,
        None,
    )
    .unwrap();
    assert_eq!(c.computed_amount_due, dec!(64.85));
    // Une concordance : l'instantané porte déjà le delta.
    let c = montant_de_comparaison(
        VatReturnKind::Annual,
        &instantane(dec!(-12), dec!(-12)),
        None,
        None,
    )
    .unwrap();
    assert_eq!(c.basis, BaseDeComparaison::Return);
    assert_eq!(c.computed_amount_due, dec!(-12));
}

#[test]
fn t6_correction_au_delta() {
    let remplacee = instantane(dec!(500), dec!(500));
    let c = montant_de_comparaison(
        VatReturnKind::Correction,
        &instantane(dec!(620), dec!(620)),
        Some(&remplacee),
        None,
    )
    .unwrap();
    assert_eq!(c.basis, BaseDeComparaison::Delta);
    assert_eq!(c.computed_amount_due, dec!(120));
    assert_eq!(c.period_total, Some(dec!(620)));
    assert!(
        montant_de_comparaison(
            VatReturnKind::Correction,
            &instantane(dec!(620), dec!(620)),
            None,
            None
        )
        .is_err()
    );
}

#[test]
fn t6_acomptes_payes() {
    let i = instantane(dec!(1000), dec!(1000));
    let c = montant_de_comparaison(VatReturnKind::Initial, &i, None, Some(dec!(0))).unwrap();
    assert_eq!(c.computed_amount_due, dec!(1000));
    assert_eq!(c.instalments_paid, Some(dec!(0)));
    let c = montant_de_comparaison(VatReturnKind::Initial, &i, None, Some(dec!(1200))).unwrap();
    assert_eq!(c.computed_amount_due, dec!(-200));
    assert_eq!(c.instalments_paid, Some(dec!(1200)));
    assert_eq!(c.basis, BaseDeComparaison::Return);
    assert_eq!(c.period_total, None);
    let remplacee = instantane(dec!(500), dec!(500));
    assert!(
        montant_de_comparaison(
            VatReturnKind::Correction,
            &i,
            Some(&remplacee),
            Some(dec!(1))
        )
        .is_err()
    );
    assert!(montant_de_comparaison(VatReturnKind::Annual, &i, None, Some(dec!(1))).is_err());
}

// ---------------------------------------------------------------------------
// T7 — les avertissements du montant
// ---------------------------------------------------------------------------

fn codes(avis: &[(&'static str, serde_json::Value)]) -> Vec<&'static str> {
    avis.iter().map(|(c, _)| *c).collect()
}

#[test]
fn t7_notices_du_montant() {
    let c = comparaison_initiale(dec!(500));
    assert!(notices_du_montant(dec!(500.00), Some("RF18539007547034"), &c).is_empty());
    let avis = notices_du_montant(dec!(480), Some("RF18539007547034"), &c);
    assert_eq!(codes(&avis), vec![NOTICE_AMOUNT_DUE_DIFFERS]);
    assert_eq!(avis[0].1["difference"], "-20.00");
    assert_eq!(avis[0].1["amountDue"], "480.00");
    assert_eq!(avis[0].1["computedAmountDue"], "500.00");
    assert_eq!(avis[0].1["basis"], "return");
    // Signe contraire : écart.
    assert_eq!(
        codes(&notices_du_montant(dec!(-500), None, &c)),
        vec![NOTICE_AMOUNT_DUE_DIFFERS]
    );
    // Montant > 0 sans référence.
    let avis = notices_du_montant(dec!(500), None, &c);
    assert_eq!(codes(&avis), vec![NOTICE_RF_REFERENCE_MISSING]);
    assert_eq!(avis[0].1["amountDue"], "500.00");
    // Montant ≤ 0 sans référence : rien.
    let r = comparaison_initiale(dec!(-510));
    assert!(notices_du_montant(dec!(-510), None, &r).is_empty());
    assert!(notices_du_montant(Decimal::ZERO, None, &comparaison_initiale(dec!(0))).is_empty());
    // Correction au total de la période.
    let remplacee = instantane(dec!(500), dec!(500));
    let k = montant_de_comparaison(
        VatReturnKind::Correction,
        &instantane(dec!(620), dec!(620)),
        Some(&remplacee),
        None,
    )
    .unwrap();
    let avis = notices_du_montant(dec!(620), Some("RF18539007547034"), &k);
    assert_eq!(
        codes(&avis),
        vec![
            NOTICE_AMOUNT_DUE_DIFFERS,
            NOTICE_AMOUNT_DUE_EQUALS_PERIOD_TOTAL
        ]
    );
    assert_eq!(avis[1].1["periodTotal"], "620.00");
    assert!(notices_du_montant(dec!(120), Some("RF18539007547034"), &k).is_empty());
}

#[test]
fn la_liste_close_des_notices() {
    assert_eq!(
        NOTICES_DU_PAIEMENT,
        [
            "VAT_AMOUNT_DUE_DIFFERS",
            "VAT_AMOUNT_DUE_EQUALS_PERIOD_TOTAL",
            "VAT_RF_REFERENCE_MISSING",
            "VAT_PAYMENT_NO_PORTAL_PDF",
            "VAT_PAYMENT_DOCUMENT_UNREADABLE",
        ]
    );
}

// ---------------------------------------------------------------------------
// T8 — la proposition
// ---------------------------------------------------------------------------

const REF_A: &str = "RF18539007547034";

fn ref_b() -> String {
    let reste = crate::types::mod97::reste_mod97("1234567RF00").unwrap();
    format!("RF{:02}1234567", 98 - reste)
}

fn piece(id: i64, qr: Option<QrLue>, pages: &[&str]) -> LecturePiece {
    LecturePiece {
        document_id: id,
        qr,
        pages: pages.iter().map(|p| p.to_string()).collect(),
    }
}

const CHIFFRES: &str = "Chiffre 200 Total 9'999.95\nChiffre 500 Montant 777.00";

#[test]
fn t8_qr_facture_prime() {
    let c = comparaison_initiale(dec!(1234.55));
    let p = proposer(
        &[piece(
            7,
            Some(QrLue {
                reference_scor: Some(REF_A.into()),
                amount: Some(dec!(1234.55)),
            }),
            &[
                CHIFFRES,
                "Référence RF18 5390 0754 7034\nMontant CHF 1'000.00",
            ],
        )],
        &[],
        &c,
    );
    assert_eq!(p.reference.status, StatutProposition::Proposed);
    assert_eq!(p.reference.value.as_ref().unwrap().as_str(), REF_A);
    assert_eq!(p.reference.source, Some(SourceProposition::QrBill));
    assert_eq!(p.reference.document_id, Some(7));
    assert_eq!(p.montant.status, StatutProposition::Proposed);
    assert_eq!(p.montant.value, Some(dec!(1234.55)));
    assert_eq!(p.montant.source, Some(SourceProposition::QrBill));
    assert_eq!(p.montant.direction, Direction::Payment);
    assert!(p.avis.is_empty(), "{:?}", p.avis);
    // La QR-facture prime même quand son montant n'est pas le montant calculé :
    // le montant du texte n'est pas lu (sinon deux candidats, ambigus).
    let p = proposer(
        &[piece(
            7,
            Some(QrLue {
                reference_scor: Some(REF_A.into()),
                amount: Some(dec!(1234.55)),
            }),
            &["Référence RF18 5390 0754 7034\nMontant CHF 1'000.00"],
        )],
        &[],
        &comparaison_initiale(dec!(999)),
    );
    assert_eq!(p.montant.status, StatutProposition::Proposed);
    assert_eq!(p.montant.value, Some(dec!(1234.55)));
    assert_eq!(p.montant.candidates.len(), 1);
    assert_eq!(codes(&p.avis), vec![NOTICE_AMOUNT_DUE_DIFFERS]);
}

#[test]
fn t8_texte_seul_page_de_la_reference() {
    let c = comparaison_initiale(dec!(1234.55));
    let p = proposer(
        &[piece(
            3,
            None,
            &[
                CHIFFRES,
                "Partie paiement\nRéférence RF18 5390 0754 7034\nMontant CHF 1'234.55\nCompte 12.00",
                CHIFFRES,
            ],
        )],
        &[],
        &c,
    );
    assert_eq!(p.reference.status, StatutProposition::Proposed);
    assert_eq!(p.reference.source, Some(SourceProposition::Text));
    assert_eq!(p.montant.status, StatutProposition::Proposed);
    assert_eq!(p.montant.value, Some(dec!(1234.55)));
    assert_eq!(p.montant.source, Some(SourceProposition::Text));
    assert_eq!(p.montant.document_id, Some(3));
    assert!(p.montant.matches_computed);
}

#[test]
fn t8_deux_references_ambigues() {
    let b = ref_b();
    let c = comparaison_initiale(dec!(50));
    let p = proposer(
        &[piece(
            1,
            None,
            &[
                &format!("Référence {REF_A}\nMontant 50.00"),
                &format!("Référence {b}\nMontant 60.00"),
            ],
        )],
        &[],
        &c,
    );
    assert_eq!(p.reference.status, StatutProposition::Ambiguous);
    assert!(p.reference.value.is_none() && p.reference.source.is_none());
    let valeurs: Vec<String> = p
        .reference
        .candidates
        .iter()
        .map(|c| c.value.as_str().to_string())
        .collect();
    assert_eq!(valeurs, vec![REF_A.to_string(), b]);
    // Les montants des deux pages, départagés par le montant calculé.
    assert_eq!(p.montant.status, StatutProposition::Proposed);
    assert_eq!(p.montant.value, Some(dec!(50.00)));
    assert!(p.montant.matches_computed);
    // Sans référence proposée, le signe suit le calcul (positif).
    assert_eq!(p.montant.direction, Direction::Payment);
    // Revue de code P1, L1 : une référence ambiguë n'est pas absente — aucune
    // `VAT_RF_REFERENCE_MISSING` (le montant égale le calcul : aucune notice).
    assert!(p.avis.is_empty(), "{:?}", p.avis);
}

#[test]
fn t8_deux_references_sur_une_ligne_ambigues() {
    // Revue de code P1, L3 : deux références collées sur une ligne.
    let b = CreditorReference::parse(&ref_b()).unwrap();
    let page = format!(
        "Référence RF18 5390 0754 7034 {}\nMontant 50.00",
        b.formatted()
    );
    let p = proposer(
        &[piece(1, None, &[&page])],
        &[],
        &comparaison_initiale(dec!(50)),
    );
    assert_eq!(p.reference.status, StatutProposition::Ambiguous);
    assert_eq!(p.reference.candidates.len(), 2);
}

#[test]
fn t8_reference_absente_signalee() {
    // Aucune référence, montant de la QR-facture positif : l'absence est dite.
    let c = comparaison_initiale(dec!(80));
    let p = proposer(
        &[piece(
            1,
            Some(QrLue {
                reference_scor: None,
                amount: Some(dec!(80.00)),
            }),
            &[],
        )],
        &[],
        &c,
    );
    assert_eq!(p.reference.status, StatutProposition::NotFound);
    assert_eq!(p.montant.value, Some(dec!(80.00)));
    assert_eq!(codes(&p.avis), vec![NOTICE_RF_REFERENCE_MISSING]);
}

#[test]
fn t8_montants_sans_egalite_ambigus() {
    let c = comparaison_initiale(dec!(99));
    let p = proposer(
        &[piece(
            1,
            None,
            &[&format!("{REF_A}\nMontant 50.00\nTotal 60.00")],
        )],
        &[],
        &c,
    );
    assert_eq!(p.montant.status, StatutProposition::Ambiguous);
    assert_eq!(p.montant.value, None);
    assert_eq!(p.montant.candidates.len(), 2);
}

#[test]
fn t8_aucune_piece() {
    let c = comparaison_initiale(dec!(99));
    let p = proposer(&[], &[], &c);
    assert_eq!(p.reference.status, StatutProposition::NotFound);
    assert_eq!(p.montant.status, StatutProposition::NotFound);
    assert_eq!(codes(&p.avis), vec![NOTICE_PAYMENT_NO_PORTAL_PDF]);
    // Une pièce illisible : pas d'absence de PDF, une notice par pièce.
    let p = proposer(&[], &[(4, "gone")], &c);
    assert_eq!(codes(&p.avis), vec![NOTICE_PAYMENT_DOCUMENT_UNREADABLE]);
    assert_eq!(p.avis[0].1["documentId"], 4);
    assert_eq!(p.avis[0].1["reason"], "gone");
}

#[test]
fn t8_signe() {
    // Référence proposée : paiement, même si le calcul est un remboursement.
    let r = comparaison_initiale(dec!(-80));
    let p = proposer(
        &[piece(1, None, &[&format!("{REF_A}\nMontant 80.00")])],
        &[],
        &r,
    );
    assert_eq!(p.montant.value, Some(dec!(80.00)));
    assert_eq!(p.montant.direction, Direction::Payment);
    assert_eq!(codes(&p.avis), vec![NOTICE_AMOUNT_DUE_DIFFERS]);
    // Sans référence, calcul négatif : remboursement. La page sans référence
    // n'est pas lue : seul le montant d'une QR-facture sans référence compte.
    let p = proposer(
        &[piece(
            1,
            Some(QrLue {
                reference_scor: None,
                amount: Some(dec!(80.00)),
            }),
            &["Montant 80.00"],
        )],
        &[],
        &r,
    );
    assert_eq!(p.reference.status, StatutProposition::NotFound);
    assert_eq!(p.montant.value, Some(dec!(-80.00)));
    assert_eq!(p.montant.direction, Direction::Refund);
    assert!(p.avis.is_empty(), "{:?}", p.avis);
}

#[test]
fn t8_scor_invalide_ecartee() {
    let c = comparaison_initiale(dec!(10));
    let p = proposer(
        &[piece(
            1,
            Some(QrLue {
                reference_scor: Some("RF19539007547034".into()),
                amount: None,
            }),
            &[&format!("Référence {REF_A}\nMontant 10.00")],
        )],
        &[],
        &c,
    );
    assert_eq!(p.reference.status, StatutProposition::Proposed);
    assert_eq!(p.reference.source, Some(SourceProposition::Text));
    assert_eq!(p.montant.source, Some(SourceProposition::Text));
}

#[test]
fn t8_montants_des_pages_sans_reference_ignores() {
    let c = comparaison_initiale(dec!(1));
    let p = proposer(&[piece(1, None, &[CHIFFRES])], &[], &c);
    assert_eq!(p.montant.status, StatutProposition::NotFound);
}

// ---------------------------------------------------------------------------
// T19 — l'échéance et le statut
// ---------------------------------------------------------------------------

fn periode(du: NaiveDate, au: NaiveDate) -> PeriodeCalendaire {
    PeriodeCalendaire { numero: 1, du, au }
}

#[test]
fn t19_echeance() {
    use VatPeriodicity::*;
    use VatReturnKind::*;
    let t3 = periode(d(2026, 7, 1), d(2026, 9, 30));
    let depot = d(2026, 10, 15);
    assert_eq!(
        echeance_du_paiement(Initial, &t3, Quarterly, dec!(10), depot),
        Some(d(2026, 11, 29))
    );
    assert_eq!(
        echeance_du_paiement(
            Initial,
            &periode(d(2026, 3, 1), d(2026, 3, 31)),
            Monthly,
            dec!(10),
            depot
        ),
        Some(d(2026, 5, 30))
    );
    assert_eq!(
        echeance_du_paiement(
            Initial,
            &periode(d(2026, 1, 1), d(2026, 6, 30)),
            HalfYearly,
            dec!(10),
            depot
        ),
        Some(d(2026, 8, 29))
    );
    assert_eq!(
        echeance_du_paiement(
            Initial,
            &periode(d(2026, 1, 1), d(2026, 12, 31)),
            Yearly,
            dec!(10),
            depot
        ),
        Some(d(2027, 2, 28))
    );
    assert_eq!(
        echeance_du_paiement(
            Initial,
            &periode(d(2027, 1, 1), d(2027, 12, 31)),
            Yearly,
            dec!(10),
            depot
        ),
        Some(d(2028, 2, 29))
    );
    for m in [dec!(10), dec!(-10)] {
        assert_eq!(echeance_du_paiement(Annual, &t3, Quarterly, m, depot), None);
    }
    assert_eq!(
        echeance_du_paiement(Initial, &t3, Quarterly, Decimal::ZERO, depot),
        None
    );
    // Remboursement : dépôt + 60 jours.
    assert_eq!(
        echeance_du_paiement(Initial, &t3, Quarterly, dec!(-10), depot),
        Some(d(2026, 12, 14))
    );
    // Rectificatif dû déposé après l'échéance de sa période : celle-ci.
    assert_eq!(
        echeance_du_paiement(Correction, &t3, Quarterly, dec!(10), d(2027, 3, 1)),
        Some(d(2026, 11, 29))
    );
}

#[test]
fn t19_statut() {
    let e = d(2026, 11, 29);
    let s = statut_du_paiement(false, dec!(10), Some(e), e);
    assert_eq!((s.status, s.interest_from), (StatutPaiement::Open, None));
    assert_eq!(s.status.as_str(), "open");
    let s = statut_du_paiement(false, dec!(10), Some(e), d(2026, 11, 30));
    assert_eq!(
        (s.status, s.interest_from),
        (StatutPaiement::Overdue, Some(d(2026, 11, 30)))
    );
    assert_eq!(s.status.as_str(), "overdue");
    let s = statut_du_paiement(true, dec!(10), Some(e), d(2027, 6, 1));
    assert_eq!((s.status, s.interest_from), (StatutPaiement::Paid, None));
    assert_eq!(s.status.as_str(), "paid");
    for (echeance, jour) in [(Some(e), d(2030, 1, 1)), (None, d(2030, 1, 1)), (None, e)] {
        let s = statut_du_paiement(false, Decimal::ZERO, echeance, jour);
        assert_eq!(
            (s.status, s.interest_from),
            (StatutPaiement::NothingDue, None)
        );
        assert_eq!(s.status.as_str(), "nothing_due");
    }
    // `paid` prime sur `nothing_due`.
    let s = statut_du_paiement(true, Decimal::ZERO, None, e);
    assert_eq!(s.status, StatutPaiement::Paid);
    // Aucune échéance pour un montant non nul (concordance) : ouvert à toute date.
    let s = statut_du_paiement(false, dec!(10), None, d(2040, 1, 1));
    assert_eq!((s.status, s.interest_from), (StatutPaiement::Open, None));
}

#[test]
fn les_references_se_reemploient() {
    // `proposer` et `trouver_dans` partagent la même règle.
    assert_eq!(CreditorReference::trouver_dans(REF_A).len(), 1);
}
