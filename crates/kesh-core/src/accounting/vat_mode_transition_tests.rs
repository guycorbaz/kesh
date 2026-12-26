//! Tests de la Story 87-3a — transition convenu ↔ reçu, logique pure.

use std::collections::BTreeMap;

use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;
use crate::accounting::vat_codes::VatMethod;
use crate::accounting::vat_settings::{VatConsideration, VatPeriodicity};
use crate::accounting::vat_transfert::{ResteImpose, ResteSansImpot};

fn an(year: i32, method: VatMethod, consideration: VatConsideration) -> ReglageAnnee {
    ReglageAnnee {
        year,
        method,
        periodicity: VatPeriodicity::Quarterly,
        consideration,
        received_authorized_on: None,
        afc_reference: None,
        prices_include_vat: false,
        round_payable_to_5ct: false,
    }
}

const E: VatMethod = VatMethod::Effective;
const A: VatConsideration = VatConsideration::Agreed;
const R: VatConsideration = VatConsideration::Received;

fn facture(id: i64) -> PieceTransition {
    PieceTransition {
        genre: GenrePiece::Facture,
        id,
    }
}

fn fournisseur(id: i64) -> PieceTransition {
    PieceTransition {
        genre: GenrePiece::FactureFournisseur,
        id,
    }
}

fn tax(code: i64, compte: i64, cote: Cote, montant: Decimal) -> LigneDeLaPiece {
    LigneDeLaPiece {
        code_id: code,
        compte_id: compte,
        role: VatLineRole::Tax,
        cote,
        montant,
    }
}

fn base(code: i64, compte: i64, cote: Cote, montant: Decimal) -> LigneDeLaPiece {
    LigneDeLaPiece {
        code_id: code,
        compte_id: compte,
        role: VatLineRole::Base,
        cote,
        montant,
    }
}

fn piece(
    p: PieceTransition,
    ttc: Decimal,
    du: Decimal,
    ventes: Vec<LigneDeLaPiece>,
) -> PieceOuverte {
    PieceOuverte {
        piece: p,
        label: format!("P{}", p.id),
        du,
        ttc,
        codee: !ventes.is_empty(),
        ventes,
        restes: BTreeMap::new(),
        restes_incoherents: false,
        sortie_du_differe: None,
    }
}

fn comptes() -> ComptesCibles {
    ComptesCibles {
        tva_due: Some(2200),
        impot_prealable: Some(1170),
        differe_vente: Some(2201),
        differe_achat: Some(1171),
    }
}

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

// ---------------------------------------------------------------------------
// AC-1, AC-3 — le sens
// ---------------------------------------------------------------------------

#[test]
fn sens_six_cas() {
    let ca = an(2026, E, A);
    let cr = an(2027, E, R);
    assert_eq!(
        sens_de_la_transition(2027, Some(&ca), None),
        Err(NonApplicable::AnneeNonReglee(2027))
    );
    assert_eq!(
        NonApplicable::AnneeNonReglee(2027).reason(2027),
        "year_not_set"
    );
    assert_eq!(
        sens_de_la_transition(2027, None, Some(&cr)),
        Err(NonApplicable::AnneeNonReglee(2026))
    );
    assert_eq!(
        NonApplicable::AnneeNonReglee(2026).reason(2027),
        "previous_year_not_set"
    );
    assert_eq!(
        sens_de_la_transition(2027, Some(&ca), Some(&an(2027, E, A))),
        Err(NonApplicable::MemeMode)
    );
    assert_eq!(NonApplicable::MemeMode.reason(2027), "same_consideration");
    assert_eq!(
        sens_de_la_transition(2027, Some(&ca), Some(&cr)),
        Ok(SensTransition::ConvenuVersRecu)
    );
    assert_eq!(
        sens_de_la_transition(2027, Some(&an(2026, E, R)), Some(&an(2027, E, A))),
        Ok(SensTransition::RecuVersConvenu)
    );
    // TDFN en N, taux forfaitaire, changement de méthode : non servis — dès que
    // la méthode ou le mode change (Story 87-3b, revue P1, M-3).
    for (p, n) in [
        (an(2026, E, A), an(2027, VatMethod::NetTaxRate, R)),
        (
            an(2026, VatMethod::FlatRate, A),
            an(2027, VatMethod::FlatRate, R),
        ),
        (
            an(2026, VatMethod::NetTaxRate, R),
            an(2027, VatMethod::NetTaxRate, A),
        ),
        (an(2026, VatMethod::NetTaxRate, A), an(2027, E, A)),
    ] {
        assert_eq!(
            sens_de_la_transition(2027, Some(&p), Some(&n)),
            Err(NonApplicable::MethodeNonServie)
        );
    }
    assert_eq!(
        NonApplicable::MethodeNonServie.reason(2027),
        "method_not_served"
    );
    assert_eq!(
        transition_de_methode(Some(&ca), Some(&cr)),
        Err(NonApplicable::MethodeNonServie)
    );
}

/// Story 87-3b (revue P1, M-3) — deux années à la même méthode et au même mode,
/// fût-ce la TDFN ou le taux forfaitaire : rien ne change, aucune transition
/// n'est due, et le motif le dit (`same_consideration`) au lieu d'annoncer une
/// transition « pas encore proposée ».
#[test]
fn meme_methode_et_meme_mode_hors_methode_effective() {
    for m in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        for c in [A, R] {
            assert_eq!(
                sens_de_la_transition(2027, Some(&an(2026, m, c)), Some(&an(2027, m, c))),
                Err(NonApplicable::MemeMode),
                "{m:?} {c:?}"
            );
        }
    }
}

// ---------------------------------------------------------------------------
// AC-2 — convenu → reçu
// ---------------------------------------------------------------------------

/// Facture à deux codes (8,1 % et 2,6 %), 1 081 + 513 = 1 594 TTC, réglée à
/// 40 % en `N − 1` : parts à 60 % ; mutation M1 (part sur le TTC entier).
#[test]
fn convenu_vers_recu_deux_codes_regle_a_40() {
    let p = piece(
        facture(1),
        dec!(1594.00),
        dec!(956.40),
        vec![
            base(10, 3200, Cote::Vente, dec!(1000.00)),
            tax(10, 2200, Cote::Vente, dec!(81.00)),
            base(11, 3210, Cote::Vente, dec!(500.00)),
            tax(11, 2200, Cote::Vente, dec!(13.00)),
        ],
    );
    let prop = proposer(SensTransition::ConvenuVersRecu, &[p], comptes());
    assert!(prop.ignorees.is_empty());
    assert_eq!(prop.pieces.len(), 1);
    let lots = &prop.pieces[0].lots;
    assert_eq!(lots.len(), 1);
    assert_eq!(lots[0].compte_tva_origine, Some(2200));
    assert_eq!(lots[0].cote, Cote::Vente);
    assert_eq!(
        lots[0].parts_imposees,
        vec![
            PartImposee {
                code_id: 10,
                compte_differe_id: 2201,
                impot: dec!(48.60),
                base: dec!(600.00),
            },
            PartImposee {
                code_id: 11,
                compte_differe_id: 2201,
                impot: dec!(7.80),
                base: dec!(300.00),
            },
        ]
    );
}

/// L'exemple chiffré de la fiche : 1 081, 400 encaissés → 51,03 et 629,97.
#[test]
fn convenu_vers_recu_exemple_de_la_fiche() {
    let p = piece(
        facture(1),
        dec!(1081.00),
        dec!(681.00),
        vec![
            base(10, 3200, Cote::Vente, dec!(1000.00)),
            tax(10, 2200, Cote::Vente, dec!(81.00)),
        ],
    );
    let prop = proposer(SensTransition::ConvenuVersRecu, &[p], comptes());
    let part = &prop.pieces[0].lots[0].parts_imposees[0];
    assert_eq!(part.impot, dec!(51.03));
    assert_eq!(part.base, dec!(629.97));
}

#[test]
fn convenu_vers_recu_facture_fournisseur_parts_entieres() {
    let p = piece(
        fournisseur(5),
        dec!(1081.00),
        dec!(1081.00),
        vec![
            base(20, 4000, Cote::Achat, dec!(1000.00)),
            tax(20, 1170, Cote::Achat, dec!(81.00)),
        ],
    );
    let prop = proposer(SensTransition::ConvenuVersRecu, &[p], comptes());
    let lot = &prop.pieces[0].lots[0];
    assert_eq!(lot.cote, Cote::Achat);
    assert_eq!(lot.compte_tva_origine, Some(1170));
    assert_eq!(lot.parts_imposees[0].impot, dec!(81.00));
    assert_eq!(lot.parts_imposees[0].base, dec!(1000.00));
    assert_eq!(lot.parts_imposees[0].compte_differe_id, 1171);
}

#[test]
fn convenu_vers_recu_non_codee_et_deja_differee_ignorees() {
    let non_codee = piece(facture(1), dec!(100), dec!(100), vec![]);
    let mut differee = piece(
        facture(2),
        dec!(108.10),
        dec!(108.10),
        vec![base(10, 3200, Cote::Vente, dec!(100))],
    );
    differee.restes.insert(
        Cote::Vente,
        RestesDuCote {
            imposes: vec![ResteImpose {
                code_id: 10,
                compte_differe_id: 2201,
                impot: dec!(8.10),
                base: dec!(100),
            }],
            sans_impot: vec![],
        },
    );
    let prop = proposer(
        SensTransition::ConvenuVersRecu,
        &[differee, non_codee],
        comptes(),
    );
    assert!(prop.pieces.is_empty());
    assert_eq!(
        prop.ignorees
            .iter()
            .map(|i| (i.piece.id, i.motif))
            .collect::<Vec<_>>(),
        vec![(1, MotifIgnore::NonCodee), (2, MotifIgnore::DejaDifferee)]
    );
}

/// Deux codes, chacun sur son compte de TVA : deux lots, chaque retrait sur son
/// compte (M11).
#[test]
fn convenu_vers_recu_deux_comptes_de_tva_d_origine() {
    let p = piece(
        facture(1),
        dec!(1594.00),
        dec!(1594.00),
        vec![
            base(10, 3200, Cote::Vente, dec!(1000.00)),
            tax(10, 2200, Cote::Vente, dec!(81.00)),
            base(11, 3210, Cote::Vente, dec!(500.00)),
            tax(11, 2205, Cote::Vente, dec!(13.00)),
            base(12, 3300, Cote::Vente, dec!(50.00)),
        ],
    );
    let prop = proposer(SensTransition::ConvenuVersRecu, &[p], comptes());
    let lots = &prop.pieces[0].lots;
    assert_eq!(
        lots.iter()
            .map(|l| l.compte_tva_origine)
            .collect::<Vec<_>>(),
        vec![Some(2200), Some(2205)]
    );
    assert_eq!(lots[0].parts_imposees[0].code_id, 10);
    assert_eq!(lots[1].parts_imposees[0].code_id, 11);
    // Les parts sans impôt dans le premier lot.
    assert_eq!(lots[0].parts_sans_impot.len(), 1);
    assert!(lots[1].parts_sans_impot.is_empty());
}

/// Pièce aux seuls codes sans impôt : un lot sans compte de TVA, aucun compte
/// exigé (M12).
#[test]
fn convenu_vers_recu_seuls_codes_sans_impot() {
    let p = piece(
        facture(1),
        dec!(500.00),
        dec!(500.00),
        vec![base(12, 3300, Cote::Vente, dec!(500.00))],
    );
    let prop = proposer(
        SensTransition::ConvenuVersRecu,
        &[p],
        ComptesCibles::default(),
    );
    let lots = &prop.pieces[0].lots;
    assert_eq!(lots.len(), 1);
    assert_eq!(lots[0].compte_tva_origine, None);
    assert!(lots[0].parts_imposees.is_empty());
    assert_eq!(lots[0].parts_sans_impot[0].base, dec!(500.00));
    assert_eq!(
        comptes_requis(SensTransition::ConvenuVersRecu, &prop),
        ComptesRequis::default()
    );
}

/// Compte différé non résolu : la proposition est servie, la part porte
/// `COMPTE_NON_RESOLU` (C-3a-16) et le compte est exigé.
#[test]
fn convenu_vers_recu_compte_differe_non_resolu() {
    let p = piece(
        facture(1),
        dec!(108.10),
        dec!(108.10),
        vec![
            base(10, 3200, Cote::Vente, dec!(100)),
            tax(10, 2200, Cote::Vente, dec!(8.10)),
        ],
    );
    let prop = proposer(
        SensTransition::ConvenuVersRecu,
        &[p],
        ComptesCibles::default(),
    );
    assert_eq!(
        prop.pieces[0].lots[0].parts_imposees[0].compte_differe_id,
        COMPTE_NON_RESOLU
    );
    let r = comptes_requis(SensTransition::ConvenuVersRecu, &prop);
    assert!(r.differe_vente && !r.differe_achat && !r.tva_due && !r.impot_prealable);
}

// ---------------------------------------------------------------------------
// AC-2 — reçu → convenu
// ---------------------------------------------------------------------------

fn differee(p: PieceTransition, du: Decimal, impot: Decimal, b: Decimal) -> PieceOuverte {
    let mut restes = BTreeMap::new();
    restes.insert(
        p.genre.cote(),
        RestesDuCote {
            imposes: vec![ResteImpose {
                code_id: 10,
                compte_differe_id: 2201,
                impot,
                base: b,
            }],
            sans_impot: vec![ResteSansImpot {
                code_id: 12,
                compte_id: 3300,
                base: dec!(20.00),
            }],
        },
    );
    PieceOuverte {
        piece: p,
        label: "P".into(),
        du,
        ttc: dec!(1101.00),
        codee: true,
        ventes: vec![],
        restes,
        restes_incoherents: false,
        sortie_du_differe: None,
    }
}

/// Le reste **entier** par `calculer_transfert` (une seule formule).
#[test]
fn recu_vers_convenu_reste_entier() {
    let p = differee(facture(1), dec!(560.50), dec!(40.50), dec!(500.00));
    let prop = proposer(
        SensTransition::RecuVersConvenu,
        std::slice::from_ref(&p),
        comptes(),
    );
    let lot = &prop.pieces[0].lots[0];
    let attendu = calculer_transfert(&EntreeTransfert {
        cote: Cote::Vente,
        imposes: p.restes[&Cote::Vente].imposes.clone(),
        sans_impot: p.restes[&Cote::Vente].sans_impot.clone(),
        regle: p.du,
        du_avant: p.du,
        issue: Issue::Encaissee,
    })
    .unwrap();
    assert_eq!(lot.transfert(), attendu);
    assert_eq!(lot.parts_imposees[0].impot, dec!(40.50));
    assert_eq!(lot.compte_tva_origine, None);
    let r = comptes_requis(SensTransition::RecuVersConvenu, &prop);
    assert!(r.tva_due && !r.impot_prealable && !r.differe_vente);
}

/// Pièce non codée → ignorée `not_coded` ; pièce codée à reste vide → absente
/// (M13).
#[test]
fn recu_vers_convenu_non_codee_et_codee_a_reste_vide() {
    let non_codee = piece(facture(1), dec!(100), dec!(100), vec![]);
    let mut codee_vide = piece(facture(2), dec!(100), dec!(100), vec![]);
    codee_vide.codee = true;
    let prop = proposer(
        SensTransition::RecuVersConvenu,
        &[non_codee, codee_vide],
        comptes(),
    );
    assert!(prop.pieces.is_empty());
    assert_eq!(prop.ignorees.len(), 1);
    assert_eq!(prop.ignorees[0].piece.id, 1);
    assert_eq!(prop.ignorees[0].motif, MotifIgnore::NonCodee);
}

#[test]
fn recu_vers_convenu_reste_incoherent_ignore() {
    let p = differee(facture(1), dec!(100), dec!(-1.00), dec!(10));
    let prop = proposer(SensTransition::RecuVersConvenu, &[p], comptes());
    assert!(prop.pieces.is_empty());
    assert_eq!(prop.ignorees[0].motif, MotifIgnore::ResteIncoherent);
}

/// Revue de l'étape 0 (L5) — une pièce écrite en différé, à reste nul (reçu →
/// convenu → reçu) : déjà différée, non absente.
#[test]
fn convenu_vers_recu_piece_ecrite_en_differe_a_reste_nul() {
    let mut p = differee(facture(1), dec!(100), dec!(0), dec!(0));
    p.restes.get_mut(&Cote::Vente).unwrap().sans_impot.clear();
    let prop = proposer(SensTransition::ConvenuVersRecu, &[p], comptes());
    assert!(prop.pieces.is_empty());
    assert_eq!(prop.ignorees[0].motif, MotifIgnore::DejaDifferee);
}

#[test]
fn lecture_incoherente_ignoree_dans_les_deux_sens() {
    let mut p = differee(facture(1), dec!(100), dec!(8.10), dec!(100));
    p.restes_incoherents = true;
    for sens in [
        SensTransition::RecuVersConvenu,
        SensTransition::ConvenuVersRecu,
    ] {
        let prop = proposer(sens, std::slice::from_ref(&p), comptes());
        assert!(prop.pieces.is_empty());
        assert_eq!(prop.ignorees[0].motif, MotifIgnore::ResteIncoherent);
    }
}

#[test]
fn recu_vers_convenu_reste_nul_absent() {
    let p = differee(facture(1), dec!(100), dec!(0), dec!(0));
    let mut p = p;
    p.restes.get_mut(&Cote::Vente).unwrap().sans_impot.clear();
    let prop = proposer(SensTransition::RecuVersConvenu, &[p], comptes());
    assert!(prop.pieces.is_empty() && prop.ignorees.is_empty());
}

// ---------------------------------------------------------------------------
// AC-4 — forme canonique
// ---------------------------------------------------------------------------

fn prop_simple(du: Decimal) -> Proposition {
    proposer(
        SensTransition::ConvenuVersRecu,
        &[piece(
            facture(1),
            dec!(1081.00),
            du,
            vec![
                base(10, 3200, Cote::Vente, dec!(1000.00)),
                tax(10, 2200, Cote::Vente, dec!(81.00)),
            ],
        )],
        comptes(),
    )
}

#[test]
fn forme_canonique_stable_et_sensible() {
    let s = SensTransition::ConvenuVersRecu;
    let jour = d(2027, 1, 1);
    let a = forme_canonique(s, jour, &prop_simple(dec!(681)), &comptes());
    assert_eq!(
        a,
        forme_canonique(s, jour, &prop_simple(dec!(681)), &comptes())
    );
    // Montant.
    assert_ne!(
        a,
        forme_canonique(s, jour, &prop_simple(dec!(600)), &comptes())
    );
    // Date et sens.
    assert_ne!(
        a,
        forme_canonique(s, d(2028, 1, 1), &prop_simple(dec!(681)), &comptes())
    );
    assert_ne!(
        a,
        forme_canonique(
            SensTransition::RecuVersConvenu,
            jour,
            &prop_simple(dec!(681)),
            &comptes()
        )
    );
    // Pièce.
    let mut autre = prop_simple(dec!(681));
    autre.pieces[0].piece.id = 2;
    assert_ne!(a, forme_canonique(s, jour, &autre, &comptes()));
    // Compte d'origine d'un lot.
    let mut autre = prop_simple(dec!(681));
    autre.pieces[0].lots[0].compte_tva_origine = Some(2205);
    assert_ne!(a, forme_canonique(s, jour, &autre, &comptes()));
    // Compte exigé (différé de vente) changé ou non résolu.
    let c2 = ComptesCibles {
        differe_vente: Some(9999),
        ..comptes()
    };
    assert_ne!(a, forme_canonique(s, jour, &prop_simple(dec!(681)), &c2));
    let c3 = ComptesCibles {
        differe_vente: None,
        ..comptes()
    };
    let f3 = forme_canonique(s, jour, &prop_simple(dec!(681)), &c3);
    assert!(f3.contains("C|differe_vente|-"), "{f3}");
    // Compte non exigé : même chaîne.
    let c4 = ComptesCibles {
        tva_due: Some(1),
        impot_prealable: None,
        differe_achat: Some(7),
        ..comptes()
    };
    assert_eq!(a, forme_canonique(s, jour, &prop_simple(dec!(681)), &c4));
}

#[test]
fn proposition_vide_a_une_forme() {
    let vide = Proposition::default();
    let f = forme_canonique(
        SensTransition::ConvenuVersRecu,
        d(2027, 1, 1),
        &vide,
        &comptes(),
    );
    assert_eq!(f, "S|agreed_to_received|2027-01-01\n");
}

/// Revue P2 (M-1) — reçu → convenu, pièce aux seuls codes sans impôt : un lot
/// sans part imposée, aucun compte exigé (M12).
#[test]
fn recu_vers_convenu_seuls_codes_sans_impot_n_exige_aucun_compte() {
    let mut restes = BTreeMap::new();
    restes.insert(
        Cote::Vente,
        RestesDuCote {
            imposes: vec![],
            sans_impot: vec![ResteSansImpot {
                code_id: 12,
                compte_id: 3300,
                base: dec!(300.00),
            }],
        },
    );
    let p = PieceOuverte {
        piece: facture(1),
        label: "P".into(),
        du: dec!(300.00),
        ttc: dec!(300.00),
        codee: true,
        ventes: vec![],
        restes,
        restes_incoherents: false,
        sortie_du_differe: None,
    };
    let prop = proposer(
        SensTransition::RecuVersConvenu,
        &[p],
        ComptesCibles::default(),
    );
    let lot = &prop.pieces[0].lots[0];
    assert!(lot.parts_imposees.is_empty());
    assert_eq!(lot.parts_sans_impot[0].base, dec!(300.00));
    assert_eq!(
        comptes_requis(SensTransition::RecuVersConvenu, &prop),
        ComptesRequis::default()
    );
}

// ---------------------------------------------------------------------------
// Story 87-6a1 (AC-10) — la pièce à re-différer, signalée
// ---------------------------------------------------------------------------

fn ligne_differee(
    code: i64,
    compte: i64,
    role: VatLineRole,
    cote: Cote,
    m: Decimal,
) -> LigneDeLaPiece {
    LigneDeLaPiece {
        code_id: code,
        compte_id: compte,
        role,
        cote,
        montant: m,
    }
}

/// Une pièce écrite en reçu, à reste nul, sortie du différé par la transition.
fn sortie(p: PieceTransition, ttc: Decimal, du: Decimal, s: SortieDuDiffere) -> PieceOuverte {
    let mut restes = BTreeMap::new();
    restes.insert(p.genre.cote(), RestesDuCote::default());
    PieceOuverte {
        piece: p,
        label: "P".into(),
        du,
        ttc,
        codee: true,
        ventes: vec![],
        restes,
        restes_incoherents: false,
        sortie_du_differe: Some(s),
    }
}

fn vente_1081() -> SortieDuDiffere {
    SortieDuDiffere {
        lignes: vec![
            ligne_differee(10, 3200, VatLineRole::BaseDeferred, Cote::Vente, dec!(1000)),
            ligne_differee(10, 2201, VatLineRole::TaxDeferred, Cote::Vente, dec!(81)),
        ],
        comptes_tva: [((Cote::Vente, 10), 2200)].into_iter().collect(),
        sorties: [((Cote::Vente, 10), (dec!(1000), dec!(81)))]
            .into_iter()
            .collect(),
    }
}

/// Revue P1 (M-3) — l'encaissement d'avant la transition (540,50) annulé après
/// elle : le différé porte de nouveau 40,50 / 500 au reste dû entier de 1081 ;
/// l'écart, borné par ce que la transition a sorti (40,50 / 500), est signalé ;
/// le différé complet (81 / 1000) n'est plus signalé. Mutations : sans la
/// soustraction du reste, 81 ; sans la borne, 81 aussi quand la transition n'a
/// sorti que 40,50.
#[test]
fn encaissement_annule_apres_la_transition_l_ecart_seul() {
    let reste = |impot, base| RestesDuCote {
        imposes: vec![ResteImpose {
            code_id: 10,
            compte_differe_id: 2201,
            impot,
            base,
        }],
        sans_impot: vec![],
    };
    let mut s = vente_1081();
    s.sorties
        .insert((Cote::Vente, 10), (dec!(500.00), dec!(40.50)));
    let mut p = sortie(facture(1), dec!(1081.00), dec!(1081.00), s.clone());
    p.restes
        .insert(Cote::Vente, reste(dec!(40.50), dec!(500.00)));
    let prop = proposer(SensTransition::ConvenuVersRecu, &[p.clone()], comptes());
    assert_eq!(prop.ignorees[0].motif, MotifIgnore::ReDiffererRequis);
    assert_eq!(
        prop.ignorees[0].a_reprendre,
        vec![PartAReprendre {
            cote: Cote::Vente,
            code_id: 10,
            compte_tva: Some(2200),
            base: dec!(500.00),
            impot: dec!(40.50),
        }]
    );
    // La borne : un reste nul, la transition n'ayant sorti que 40,50.
    p.restes.insert(Cote::Vente, RestesDuCote::default());
    assert_eq!(
        parts_a_reprendre(&p, &s)
            .iter()
            .map(|x| (x.base, x.impot))
            .collect::<Vec<_>>(),
        vec![(dec!(500.00), dec!(40.50))]
    );
    // Le différé complet : rien à reprendre, `already_deferred`.
    p.restes.insert(Cote::Vente, reste(dec!(81), dec!(1000)));
    let prop = proposer(SensTransition::ConvenuVersRecu, &[p], comptes());
    assert_eq!(prop.ignorees[0].motif, MotifIgnore::DejaDifferee);
    assert!(prop.ignorees[0].a_reprendre.is_empty());
}

/// Le motif et le montant au reste dû : 81 / 1000 sans paiement, 40,50 / 500 au
/// reste de 540,50 ; rien de proposé, et la forme canonique porte le motif.
#[test]
fn piece_a_re_differer_signalee_au_reste_du() {
    for (du, impot, b) in [
        (dec!(1081.00), dec!(81.00), dec!(1000.00)),
        (dec!(540.50), dec!(40.50), dec!(500.00)),
    ] {
        let p = sortie(facture(1), dec!(1081.00), du, vente_1081());
        let prop = proposer(SensTransition::ConvenuVersRecu, &[p], comptes());
        assert!(prop.pieces.is_empty());
        assert_eq!(prop.ignorees[0].motif, MotifIgnore::ReDiffererRequis);
        assert_eq!(
            prop.ignorees[0].a_reprendre,
            vec![PartAReprendre {
                cote: Cote::Vente,
                code_id: 10,
                compte_tva: Some(2200),
                base: b,
                impot,
            }]
        );
        let f = forme_canonique(
            SensTransition::ConvenuVersRecu,
            d(2029, 1, 1),
            &prop,
            &comptes(),
        );
        assert!(f.contains("X|invoice|1|redeferral_required\n"), "{f}");
        assert!(!f.contains("40.50") && !f.contains("81.00"), "{f}");
    }
}

/// Acquisition : deux entrées (vente : TVA due, base 0 ; achat : impôt préalable,
/// base portée une fois) ; code sans impôt : impôt 0, compte nul.
#[test]
fn acquisition_et_code_sans_impot() {
    let s = SortieDuDiffere {
        lignes: vec![
            ligne_differee(20, 4000, VatLineRole::BaseDeferred, Cote::Achat, dec!(1000)),
            ligne_differee(20, 2201, VatLineRole::TaxDeferred, Cote::Vente, dec!(81)),
            ligne_differee(20, 1171, VatLineRole::TaxDeferred, Cote::Achat, dec!(81)),
            ligne_differee(30, 4000, VatLineRole::BaseDeferred, Cote::Achat, dec!(200)),
        ],
        comptes_tva: [((Cote::Vente, 20), 2200), ((Cote::Achat, 20), 1170)]
            .into_iter()
            .collect(),
        sorties: [
            ((Cote::Vente, 20), (dec!(1000), dec!(81))),
            ((Cote::Achat, 20), (dec!(1000), dec!(81))),
            ((Cote::Achat, 30), (dec!(200), Decimal::ZERO)),
        ]
        .into_iter()
        .collect(),
    };
    let p = sortie(fournisseur(2), dec!(1200), dec!(1200), s);
    let prop = proposer(SensTransition::ConvenuVersRecu, &[p], comptes());
    let a = &prop.ignorees[0].a_reprendre;
    assert_eq!(
        a.iter()
            .map(|x| (x.code_id, x.cote, x.compte_tva, x.base, x.impot))
            .collect::<Vec<_>>(),
        vec![
            (20, Cote::Vente, Some(2200), dec!(0.00), dec!(81.00)),
            (20, Cote::Achat, Some(1170), dec!(1000.00), dec!(81.00)),
            (30, Cote::Achat, None, dec!(200.00), dec!(0.00)),
        ]
    );
}

/// Sans sortie du différé (aucune transition, ou contre-passée), la pièce écrite
/// en reçu à reste nul reste `already_deferred` ; à reste non nul, aussi.
#[test]
fn sans_sortie_ou_a_reste_non_nul_deja_differee() {
    let mut p = sortie(facture(1), dec!(1081), dec!(1081), vente_1081());
    p.sortie_du_differe = None;
    let prop = proposer(SensTransition::ConvenuVersRecu, &[p], comptes());
    assert_eq!(prop.ignorees[0].motif, MotifIgnore::DejaDifferee);
    let mut p = sortie(facture(1), dec!(1081), dec!(1081), vente_1081());
    p.restes.insert(
        Cote::Vente,
        RestesDuCote {
            imposes: vec![ResteImpose {
                code_id: 10,
                compte_differe_id: 2201,
                impot: dec!(81),
                base: dec!(1000),
            }],
            sans_impot: vec![],
        },
    );
    let prop = proposer(SensTransition::ConvenuVersRecu, &[p], comptes());
    assert_eq!(prop.ignorees[0].motif, MotifIgnore::DejaDifferee);
    assert!(prop.ignorees[0].a_reprendre.is_empty());
}
