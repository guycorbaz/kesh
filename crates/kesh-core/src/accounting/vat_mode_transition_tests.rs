//! Tests de la Story 87-3a — transition convenu ↔ reçu, logique pure.

use std::collections::{BTreeMap, BTreeSet};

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
        differees: vec![],
        passages: Passages::default(),
        annee_en_recu: false,
        apres: vec![],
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
        vec![
            base(10, 3200, Cote::Vente, dec!(100)),
            tax(10, 2200, Cote::Vente, dec!(8.10)),
        ],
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
        differees: vec![],
        passages: Passages::default(),
        annee_en_recu: false,
        apres: vec![],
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
    p.differees = vec![
        en_differe(base(10, 3200, Cote::Vente, dec!(1000))),
        en_differe(tax(10, 2201, Cote::Vente, dec!(81))),
    ];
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
        differees: vec![],
        passages: Passages::default(),
        annee_en_recu: false,
        apres: vec![],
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
// Story 87-7b1 — la part ordinaire du reste dû
// ---------------------------------------------------------------------------

fn en_differe(l: LigneDeLaPiece) -> LigneDeLaPiece {
    let role = if l.role == VatLineRole::Tax {
        VatLineRole::TaxDeferred
    } else {
        VatLineRole::BaseDeferred
    };
    LigneDeLaPiece { role, ..l }
}

/// Une facture client de 1081 (1000 + 81, code 10), entièrement due : écrite au
/// convenu ou en reçu, passée par les transitions `tva` (compte, impôt signé :
/// positif quand la transition déclare), dont `(impôt, base)` restent au différé.
fn apres(
    convenu: bool,
    tva: &[(i64, Decimal)],
    reste: (Decimal, Decimal),
    reglements: u32,
) -> PieceOuverte {
    let ventes = vec![
        base(10, 3200, Cote::Vente, dec!(1000)),
        tax(10, 2200, Cote::Vente, dec!(81)),
    ];
    let mut p = piece(facture(1), dec!(1081), dec!(1081), ventes);
    if !convenu {
        p.differees = p.ventes.drain(..).map(en_differe).collect();
    }
    if !convenu || !tva.is_empty() {
        let mut r = RestesDuCote::default();
        r.imposes.push(ResteImpose {
            code_id: 10,
            compte_differe_id: 2201,
            impot: reste.0,
            base: reste.1,
        });
        p.restes.insert(Cote::Vente, r);
    }
    let net: Decimal = tva.iter().map(|(_, m)| -*m).sum();
    if !tva.is_empty() {
        p.passages.apport_impose.insert(
            (Cote::Vente, 10),
            (au_centime(net * dec!(1000) / dec!(81)), net),
        );
    }
    p.passages.tva = tva
        .iter()
        .map(|(c, m)| tax(10, *c, Cote::Vente, *m))
        .collect();
    p.passages.reglements = reglements;
    p
}

/// Les parts ordinaires `(compte, impôt, base)`.
fn ordinaires(p: &PieceOuverte) -> Vec<(i64, Decimal, Decimal)> {
    parts_ordinaires(p)
        .into_iter()
        .map(|x| (x.compte_id, x.impot, x.base))
        .collect()
}

/// T-1 (AC-1) — les onze états de la table : `(nom, écrite au convenu, transitions,
/// différé, ordinaire)`, la facture encore entièrement due.
#[test]
fn les_onze_etats() {
    let (q, d) = (dec!(81), dec!(40.50));
    let z = Decimal::ZERO;
    #[rustfmt::skip]
    let etats: Vec<(&str, bool, Vec<Decimal>, Decimal, Decimal)> = vec![
        ("A", true, vec![], z, q),
        ("B", false, vec![], q, z),
        ("C", true, vec![-q], q, z),
        ("D", false, vec![q], z, q),
        ("E", true, vec![-q, q], z, q),
        ("F", false, vec![q, -q], q, z),
        ("G", true, vec![-q, q, -q], q, z),
        ("H", false, vec![q, -q, q], z, q),
        ("M1", false, vec![d], d, d),
        ("M2", true, vec![-q, d], d, d),
        ("M3", true, vec![-d], d, d),
    ];
    assert_eq!(etats.len(), 11);
    for (nom, convenu, tva, porte, attendu) in etats {
        let tva: Vec<_> = tva.into_iter().map(|m| (2200, m)).collect();
        let en_base = |x: Decimal| x * dec!(1000) / dec!(81);
        let p = apres(convenu, &tva, (porte, en_base(porte)), 0);
        let voulu = if attendu.is_zero() {
            vec![]
        } else {
            vec![(2200, attendu, en_base(attendu))]
        };
        assert_eq!(ordinaires(&p), voulu, "{nom}");
        let prop = proposer(SensTransition::ConvenuVersRecu, &[p], comptes());
        if attendu.is_zero() {
            assert_eq!(prop.ignorees[0].motif, MotifIgnore::DejaDifferee, "{nom}");
            assert!(prop.pieces.is_empty(), "{nom}");
        } else {
            let l = &prop.pieces[0].lots;
            assert_eq!(l.len(), 1, "{nom}");
            assert_eq!(l[0].compte_tva_origine, Some(2200), "{nom}");
            assert_eq!(l[0].parts_imposees[0].impot, attendu, "{nom}");
            assert_eq!(l[0].parts_imposees[0].compte_differe_id, 2201, "{nom}");
        }
    }
}

/// T-1 — l'attendu se prend sur la TVA du **reste dû** : D, la moitié encaissée.
#[test]
fn l_attendu_est_la_tva_du_reste_du() {
    let mut p = apres(false, &[(2200, dec!(81))], (dec!(0), dec!(0)), 1);
    p.du = dec!(540.50);
    assert_eq!(ordinaires(&p), vec![(2200, dec!(40.50), dec!(500.00))]);
}

/// T-1b (AC-1) — le plafond : écrite en reçu, deux encaissements de 200 au différé,
/// 51,02 déclarés par la transition ; le prorata dirait 51,03.
#[test]
fn le_plafond_est_ce_que_kesh_a_declare() {
    let mut p = apres(false, &[(2200, dec!(51.02))], (dec!(0), dec!(0)), 2);
    p.passages
        .apport_impose
        .insert((Cote::Vente, 10), (dec!(-629.98), dec!(-51.02)));
    p.du = dec!(681);
    assert_eq!(ordinaires(&p), vec![(2200, dec!(51.02), dec!(629.97))]);

    // Un code sans impôt n'a pas de pile : le plafond seul tient le centime.
    let mut p = piece(facture(1), dec!(300), dec!(200), vec![]);
    p.differees = vec![en_differe(base(30, 3000, Cote::Vente, dec!(100)))];
    p.passages.apport_base.insert((30, 3000), dec!(-66.66));
    let parts = parts_ordinaires(&p);
    assert_eq!(parts.len(), 1);
    assert_eq!((parts[0].impot, parts[0].base), (dec!(0), dec!(66.66)));
}

/// T-2 (AC-1) — un écart d'un centime par règlement, quand le différé n'est pas
/// nul, est un arrondi ; à différé nul il reste dû.
#[test]
fn un_centime_par_reglement_est_un_arrondi() {
    let mut p = apres(
        true,
        &[(2200, dec!(-66.01))],
        (dec!(51.02), dec!(629.96)),
        2,
    );
    p.du = dec!(681);
    assert_eq!(ordinaires(&p), vec![]);
    p.passages.reglements = 0;
    assert_eq!(ordinaires(&p), vec![(2200, dec!(0.01), dec!(0.01))]);
}

/// T-7, T-7b (AC-1) — la pile : la part sort du compte de la dernière transition
/// qui a déclaré ; une ligne négative se prend sur son compte ; une part à cheval
/// sur deux comptes partage la base au prorata de l'impôt.
#[test]
fn la_pile_choisit_le_compte() {
    let z = (dec!(0), dec!(0));
    // E, le compte désigné changé avant la seconde transition.
    let p = apres(true, &[(2200, dec!(-81)), (2205, dec!(81))], z, 0);
    assert_eq!(ordinaires(&p), vec![(2205, dec!(81), dec!(1000))]);
    // D sur 2200, la moitié encaissée et re-différée, revenue sur 2205.
    let mut p = apres(
        false,
        &[(2200, dec!(81)), (2200, dec!(-40.50)), (2205, dec!(40.50))],
        z,
        1,
    );
    p.du = dec!(540.50);
    assert_eq!(ordinaires(&p), vec![(2205, dec!(40.50), dec!(500.00))]);
    // La part dépasse le sommet : 60,75 prises sur les deux comptes.
    let mut p = apres(true, &[(2200, dec!(-40.50)), (2205, dec!(40.50))], z, 1);
    p.du = dec!(810.75);
    assert_eq!(
        ordinaires(&p),
        vec![
            (2200, dec!(20.25), dec!(250.00)),
            (2205, dec!(40.50), dec!(500.00)),
        ]
    );
}

/// T-10 (AC-3) — achat en D : acquisition (deux côtés, la même base) et code sans
/// impôt (base seule, au premier lot du côté naturel).
#[test]
fn acquisition_et_code_sans_impot_re_differes() {
    let mut p = piece(fournisseur(2), dec!(1200), dec!(1200), vec![]);
    p.codee = true;
    p.differees = vec![
        en_differe(base(20, 4000, Cote::Achat, dec!(1000))),
        en_differe(tax(20, 2201, Cote::Vente, dec!(81))),
        en_differe(tax(20, 1171, Cote::Achat, dec!(81))),
        en_differe(base(30, 4000, Cote::Achat, dec!(200))),
    ];
    p.restes.insert(Cote::Achat, RestesDuCote::default());
    for c in [Cote::Vente, Cote::Achat] {
        p.passages
            .apport_impose
            .insert((c, 20), (dec!(-1000), dec!(-81)));
    }
    p.passages.apport_base.insert((30, 4000), dec!(-200));
    p.passages.tva = vec![
        tax(20, 2200, Cote::Vente, dec!(81)),
        tax(20, 1170, Cote::Achat, dec!(81)),
    ];
    let prop = proposer(SensTransition::ConvenuVersRecu, &[p], comptes());
    let lots = &prop.pieces[0].lots;
    assert_eq!(
        lots.iter()
            .map(|l| {
                let i = &l.parts_imposees[0];
                (l.cote, l.compte_tva_origine, i.impot, i.base)
            })
            .collect::<Vec<_>>(),
        vec![
            (Cote::Vente, Some(2200), dec!(81), dec!(1000)),
            (Cote::Achat, Some(1170), dec!(81), dec!(1000)),
        ]
    );
    assert!(lots[0].parts_sans_impot.is_empty());
    assert_eq!(
        lots[1].parts_sans_impot,
        vec![PartSansImpot {
            code_id: 30,
            compte_id: 4000,
            base: dec!(200)
        }]
    );
}

// ---------------------------------------------------------------------------
// Les gestes postérieurs à la première période
// ---------------------------------------------------------------------------

/// L'état après un geste (`ecriture`, le 10 du mois `mois` de 2027).
fn etat(ecriture: i64, mois: u32, du: Decimal, deja: bool) -> EtatApres {
    EtatApres {
        ecriture,
        date: d(2027, mois, 10),
        deja_dans_le_mode: deja,
        encaisse: true,
        du,
        restes: BTreeMap::new(),
        restes_incoherents: false,
        passages: Passages::default(),
    }
}

/// `(impôt, base)` de toutes les parts des lots.
fn somme(lots: &[LotDeParts]) -> (Decimal, Decimal) {
    lots.iter()
        .flat_map(|l| &l.parts_imposees)
        .fold((Decimal::ZERO, Decimal::ZERO), |(i, b), x| {
            (i + x.impot, b + x.base)
        })
}

/// La facture 1 081 de 2026, `du` à la fin de la première période de 2027.
fn mille(du: Decimal, apres: Vec<EtatApres>) -> PieceOuverte {
    PieceOuverte {
        apres,
        ..piece(
            facture(1),
            dec!(1081),
            du,
            vec![
                tax(1, 2200, Cote::Vente, dec!(81)),
                base(1, 3000, Cote::Vente, dec!(1000)),
            ],
        )
    }
}

fn corriger(p: PieceOuverte) -> CorrectionDePiece {
    let prop = proposer(SensTransition::ConvenuVersRecu, &[p], comptes());
    assert_eq!(prop.pieces.len(), 1, "{prop:?}");
    prop.pieces.into_iter().next().unwrap()
}

/// Deux règlements : chacun sa part, à sa date ; la correction est leur somme plus
/// ce qui reste dû.
#[test]
fn chaque_geste_a_sa_regularisation() {
    let c = corriger(mille(
        dec!(1081),
        vec![
            etat(71, 5, dec!(540.50), false),
            etat(72, 8, dec!(108.10), false),
        ],
    ));
    assert_eq!(somme(&c.lots), (dec!(81), dec!(1000)));
    let r: Vec<_> = c
        .regularisations
        .iter()
        .map(|r| (r.ecriture, r.date, somme(&r.lots)))
        .collect();
    assert_eq!(
        r,
        [
            (71, d(2027, 5, 10), (dec!(40.50), dec!(500))),
            (72, d(2027, 8, 10), (dec!(32.40), dec!(400))),
        ]
    );
}

/// Les arrondis se reportent au geste suivant : quels que soient les montants, la
/// correction moins ses régularisations est la part du reste dû.
#[test]
fn les_regularisations_font_la_somme_exacte() {
    let dus = [
        dec!(1080.95),
        dec!(1080.90),
        dec!(777.77),
        dec!(333.33),
        dec!(0.05),
    ];
    let etats = dus
        .iter()
        .zip(4..)
        .map(|(du, mois)| etat(i64::from(mois), mois, *du, false))
        .collect();
    let c = corriger(mille(dec!(1081), etats));
    let fin = somme(&lots_convenu_vers_recu(
        &mille(dec!(0.05), vec![]),
        comptes(),
    ));
    let regul = c
        .regularisations
        .iter()
        .map(|r| somme(&r.lots))
        .fold(fin, |a, x| (a.0 + x.0, a.1 + x.1));
    assert_eq!(somme(&c.lots), regul);
    assert_eq!(somme(&c.lots), (dec!(81), dec!(1000)));
    // À chaque régularisation, le total écrit jusque-là vaut la part éteinte jusque-là
    // (une part sans impôt au centime attend le geste suivant : seul le cumul se compare).
    // La part du reste dû s'arrondit au centime, d'où un écart d'un demi-centime au plus ;
    // un reste dont l'impôt s'arrondit à zéro ne porte plus de part, sa base est éteinte.
    let demi = dec!(0.005);
    let mut ecrit = (Decimal::ZERO, Decimal::ZERO);
    for r in &c.regularisations {
        let (i, b) = somme(&r.lots);
        assert!(i > Decimal::ZERO && b > Decimal::ZERO, "{r:?}");
        ecrit = (ecrit.0 + i, ecrit.1 + b);
        let du = dus[usize::try_from(r.ecriture - 4).unwrap()];
        let reste = |part: Decimal| du * part / dec!(1081);
        let porte = reste(dec!(81)) >= demi;
        for (lu, part) in [(ecrit.0, dec!(81)), (ecrit.1, dec!(1000))] {
            let attendu = part - if porte { reste(part) } else { Decimal::ZERO };
            assert!((lu - attendu).abs() <= demi, "{r:?} : {attendu}");
        }
    }
}

/// Une pièce dont une régularisation tombe à une date refusée est écartée en entier,
/// avec le motif du sens et du geste, et la TVA à vérifier ; les autres restent.
#[test]
fn ecarter_une_piece_reglee_hors_methode() {
    let tout = Some((dec!(81), Decimal::ZERO));
    for (sens, encaisse, motif, impots) in [
        (
            SensTransition::ConvenuVersRecu,
            true,
            "settled_outside_method",
            None,
        ),
        (
            SensTransition::ConvenuVersRecu,
            false,
            "written_off_outside_method",
            tout,
        ),
        (
            SensTransition::RecuVersConvenu,
            true,
            "settled_outside_method_undeclared",
            tout,
        ),
        // Rien n'a été reçu : rien à déclarer.
        (
            SensTransition::RecuVersConvenu,
            false,
            "settled_outside_method",
            None,
        ),
    ] {
        let etat = |ecriture, mois| EtatApres {
            encaisse,
            ..etat(ecriture, mois, dec!(0), false)
        };
        let ouverte = |id, apres| match sens {
            SensTransition::ConvenuVersRecu => PieceOuverte {
                piece: facture(id),
                ..mille(dec!(1081), apres)
            },
            SensTransition::RecuVersConvenu => PieceOuverte {
                apres,
                ..differee(facture(id), dec!(1081), dec!(81), dec!(1000))
            },
        };
        let p = proposer(
            sens,
            &[ouverte(1, vec![etat(71, 5)]), ouverte(9, vec![etat(72, 8)])],
            comptes(),
        );
        assert_eq!(p.pieces.len(), 2, "{p:?}");
        assert_eq!(
            p.dates_des_regularisations(),
            BTreeSet::from([d(2027, 5, 10), d(2027, 8, 10)])
        );
        let p = p.ecarter(sens, &BTreeSet::from([d(2027, 8, 10)]));
        assert_eq!(p.pieces.len(), 1);
        assert_eq!(p.pieces[0].piece, facture(1));
        assert_eq!(p.ignorees.len(), 1);
        assert_eq!(p.ignorees[0].piece, facture(9));
        assert_eq!(p.ignorees[0].motif.as_str(), motif);
        assert_eq!(p.ignorees[0].impots, impots);
    }
}

/// Une pièce sans impôt (exportation) écartée ne donne aucun montant à vérifier, quel
/// que soit le geste : le motif est celui qui n'en porte pas.
#[test]
fn ecarter_une_piece_sans_impot() {
    for sens in [
        SensTransition::ConvenuVersRecu,
        SensTransition::RecuVersConvenu,
    ] {
        for encaisse in [true, false] {
            let mut p = Proposition::default();
            p.pieces.push(CorrectionDePiece {
                piece: facture(9),
                label: "F-9".to_string(),
                du: dec!(1000),
                lots: Vec::new(),
                regularisations: vec![Regularisation {
                    ecriture: 72,
                    date: d(2027, 8, 10),
                    encaisse,
                    lots: vec![LotDeParts {
                        cote: Cote::Vente,
                        compte_tva_origine: None,
                        parts_imposees: Vec::new(),
                        parts_sans_impot: Vec::new(),
                    }],
                }],
            });
            let p = p.ecarter(sens, &BTreeSet::from([d(2027, 8, 10)]));
            assert!(p.est_vide());
            assert_eq!(p.ignorees[0].motif, MotifIgnore::HorsMethode);
            assert_eq!(p.ignorees[0].impots, None);
        }
    }
}

/// Un geste déjà dans le mode de `N` reste dans la correction, sans régularisation.
#[test]
fn un_geste_deja_dans_le_mode_ne_se_regularise_pas() {
    let c = corriger(mille(
        dec!(1081),
        vec![etat(71, 2, dec!(540.50), true), etat(72, 8, dec!(0), false)],
    ));
    assert_eq!(somme(&c.lots), (dec!(81), dec!(1000)));
    assert_eq!(c.regularisations.len(), 1);
    assert_eq!(c.regularisations[0].ecriture, 72);
    assert_eq!(somme(&c.regularisations[0].lots), (dec!(40.50), dec!(500)));
}

/// L'empreinte voit un geste, sa date et son montant.
#[test]
fn la_forme_canonique_voit_les_regularisations() {
    let forme = |apres| {
        let p = proposer(
            SensTransition::ConvenuVersRecu,
            &[mille(dec!(1081), apres)],
            comptes(),
        );
        forme_canonique(
            SensTransition::ConvenuVersRecu,
            d(2027, 1, 1),
            &p,
            &comptes(),
        )
    };
    let formes = [
        forme(vec![]),
        forme(vec![etat(71, 5, dec!(0), false)]),
        forme(vec![etat(72, 5, dec!(0), false)]),
        forme(vec![etat(71, 6, dec!(0), false)]),
        forme(vec![etat(71, 5, dec!(540.50), false)]),
    ];
    for (i, a) in formes.iter().enumerate() {
        for b in &formes[i + 1..] {
            assert_ne!(a, b);
        }
    }
}

/// Non codée : le motif dépend de l'année de la pièce, dans les deux sens.
#[test]
fn non_codee_d_une_annee_en_recu() {
    for sens in [
        SensTransition::ConvenuVersRecu,
        SensTransition::RecuVersConvenu,
    ] {
        for (annee_en_recu, motif) in [(false, "not_coded"), (true, "not_coded_received")] {
            let p = PieceOuverte {
                annee_en_recu,
                ..piece(facture(1), dec!(1081), dec!(1081), vec![])
            };
            let prop = proposer(sens, &[p], comptes());
            assert!(prop.est_vide());
            assert_eq!(prop.ignorees[0].motif.as_str(), motif);
        }
    }
}
