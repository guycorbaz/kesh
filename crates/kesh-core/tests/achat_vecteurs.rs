//! Story 85-7a (AC-2, AC-7 à AC-10, AC-15) — les totaux et l'assembleur de
//! l'écriture d'une facture fournisseur, par la table de vecteurs commune
//! (`fixtures/achat-vecteurs.json`, lue aussi par le miroir de l'écran 85-7b) et
//! par des écritures assemblées. Fixtures fictives.

use std::str::FromStr;

use kesh_core::accounting::purchase::{
    AssemblageAchat, CodeDeLigneAchat, CompteTvaAchat, ComptesAchat, EntreeAchat,
    FormeEcritureAchat, FormeLigneAchat, LigneAAssembler, LigneAchat, LigneEcritureAchat,
    RefusAchat, RoleEcritAchat, assembler_ecriture_achat, controler_achat, forme_ecriture_achat,
    purchase_invoice_totals,
};
use kesh_core::accounting::vat_assistant::MotifCompteTva;
use kesh_core::accounting::vat_lines::{RaisonNonServi, ServiceDocumentsCodes, VatLineRole};
use rust_decimal::Decimal;
use rust_decimal_macros::dec;
use serde_json::Value;

const CHARGE: i64 = 40;
const CHARGE_2: i64 = 41;
const CREANCIERS: i64 = 20;
const PREALABLE: i64 = 11;
const DUE: i64 = 22;

fn dec_de(v: &Value) -> Decimal {
    Decimal::from_str(v.as_str().expect("montant en chaîne")).expect("décimal")
}

fn forme_de(s: &str) -> FormeLigneAchat {
    match s {
        "ordinary" => FormeLigneAchat::Ordinaire,
        "acquisition" => FormeLigneAchat::Acquisition,
        "vat_only" => FormeLigneAchat::TvaSeule,
        autre => panic!("forme inconnue : {autre}"),
    }
}

fn comptes() -> ComptesAchat {
    ComptesAchat {
        creanciers: CREANCIERS,
        impot_prealable: Some((PREALABLE, true)),
        tva_due: Some((DUE, true)),
    }
}

fn vecteurs() -> Vec<Value> {
    let brut = include_str!("fixtures/achat-vecteurs.json");
    let v: Value = serde_json::from_str(brut).expect("JSON des vecteurs");
    v["vectors"].as_array().expect("vectors").clone()
}

/// Les lignes d'un vecteur, un code par ligne (identifiant = rang + 1).
fn lignes_du_vecteur(v: &Value) -> Vec<LigneAAssembler> {
    v["lines"]
        .as_array()
        .unwrap()
        .iter()
        .enumerate()
        .map(|(i, l)| {
            let forme = forme_de(l["form"].as_str().unwrap());
            LigneAAssembler {
                position: i + 1,
                ligne: LigneAchat {
                    forme,
                    montant: dec_de(&l["lineTotal"]),
                    taux: dec_de(&l["vatRate"]),
                    tva_saisie: l.get("vatAmount").map(dec_de),
                },
                compte_charge: CHARGE,
                code: Some(CodeDeLigneAchat {
                    id: i as i64 + 1,
                    deductible_pct: dec_de(&l["deductiblePct"]),
                    taux_acquisition: Some(dec_de(&l["codeRate"])),
                }),
                base_declaree: (forme == FormeLigneAchat::TvaSeule).then_some(dec!(1000)),
            }
        })
        .collect()
}

fn equilibree(a: &AssemblageAchat) {
    let d: Decimal = a.lignes.iter().map(|l| l.debit).sum();
    let c: Decimal = a.lignes.iter().map(|l| l.credit).sum();
    assert_eq!(d, c, "écriture déséquilibrée : {:?}", a.lignes);
    for l in &a.lignes {
        assert!(
            (l.debit > Decimal::ZERO) != (l.credit > Decimal::ZERO),
            "ligne à 0 ou des deux côtés : {l:?}"
        );
    }
}

/// AC-15 — chaque vecteur : totaux par ligne et sommes (fonction des totaux),
/// parts par ligne (assembleur, la valeur que rend la réponse de l'AC-16).
#[test]
fn la_table_de_vecteurs_est_tenue() {
    let vs = vecteurs();
    assert!(vs.len() >= 10, "au moins dix vecteurs");
    let mut formes = std::collections::BTreeSet::new();
    let mut conventions = std::collections::BTreeSet::new();
    for v in &vs {
        let nom = v["name"].as_str().unwrap();
        let pie = v["pricesIncludeVat"].as_bool().unwrap();
        conventions.insert(pie);
        let lignes = lignes_du_vecteur(v);
        let achats: Vec<LigneAchat> = lignes.iter().map(|l| l.ligne).collect();
        let t = purchase_invoice_totals(pie, &achats).expect("vecteur dans les bornes");
        assert_eq!(t.net, dec_de(&v["totals"]["net"]), "{nom} : Σ net");
        assert_eq!(t.tva, dec_de(&v["totals"]["vat"]), "{nom} : Σ TVA");
        assert_eq!(t.brut, dec_de(&v["totals"]["gross"]), "{nom} : Σ brut");
        let a = assembler_ecriture_achat(EntreeAchat {
            forme: FormeEcritureAchat::Codee,
            prices_include_vat: pie,
            lignes: &lignes,
            comptes: comptes(),
        })
        .unwrap_or_else(|r| panic!("{nom} : refus {r:?}"));
        equilibree(&a);
        assert_eq!(a.total, t.brut, "{nom} : créanciers = Σ brut");
        for (i, l) in v["lines"].as_array().unwrap().iter().enumerate() {
            formes.insert(l["form"].as_str().unwrap().to_string());
            let e = &l["expected"];
            let (m, p) = (&t.lignes[i], &a.parts[i]);
            assert_eq!(m.net, dec_de(&e["net"]), "{nom} l{i} net");
            assert_eq!(m.tva, dec_de(&e["vat"]), "{nom} l{i} TVA");
            assert_eq!(m.brut, dec_de(&e["gross"]), "{nom} l{i} brut");
            assert_eq!((p.net, p.tva, p.brut), (m.net, m.tva, m.brut));
            assert_eq!(p.deductible, dec_de(&e["deductibleVat"]), "{nom} l{i} déd.");
            assert_eq!(
                p.non_deductible,
                dec_de(&e["nonDeductibleVat"]),
                "{nom} l{i} non déd."
            );
            assert_eq!(
                p.impot_acquisition,
                dec_de(&e["acquisitionTax"]),
                "{nom} l{i} acquisition"
            );
        }
    }
    assert_eq!(formes.len(), 3, "les trois formes : {formes:?}");
    assert_eq!(conventions.len(), 2, "les deux conventions");
}

fn ligne(
    position: usize,
    forme: FormeLigneAchat,
    montant: Decimal,
    taux: Decimal,
    code: i64,
    pct: Decimal,
) -> LigneAAssembler {
    LigneAAssembler {
        position,
        ligne: LigneAchat {
            forme,
            montant,
            taux,
            tva_saisie: None,
        },
        compte_charge: CHARGE,
        code: Some(CodeDeLigneAchat {
            id: code,
            deductible_pct: pct,
            taux_acquisition: Some(dec!(8.1)),
        }),
        base_declaree: None,
    }
}

fn codee(lignes: &[LigneAAssembler]) -> Result<AssemblageAchat, RefusAchat> {
    assembler_ecriture_achat(EntreeAchat {
        forme: FormeEcritureAchat::Codee,
        prices_include_vat: false,
        lignes,
        comptes: comptes(),
    })
}

fn l(
    compte_id: i64,
    debit: Decimal,
    credit: Decimal,
    vat: Option<(i64, VatLineRole, i16, Option<Decimal>)>,
) -> LigneEcritureAchat {
    LigneEcritureAchat {
        compte_id,
        debit,
        credit,
        vat: vat.map(|(code_id, role, group, base_amount)| {
            kesh_core::accounting::vat_lines::LineVat {
                code_id,
                role,
                group,
                base_amount,
                activity_id: None,
            }
        }),
    }
}

/// AC-7 — deux lignes d'un code, une d'un autre : une base par ligne, une ligne
/// `tax` par code (groupes par identifiant croissant), créanciers au crédit.
#[test]
fn l_ecriture_codee_porte_une_base_par_ligne_et_une_tva_par_code() {
    let mut deux = ligne(
        2,
        FormeLigneAchat::Ordinaire,
        dec!(50),
        dec!(8.1),
        7,
        dec!(100),
    );
    deux.compte_charge = CHARGE_2;
    let lignes = [
        ligne(
            1,
            FormeLigneAchat::Ordinaire,
            dec!(100),
            dec!(8.1),
            7,
            dec!(100),
        ),
        deux,
        ligne(
            3,
            FormeLigneAchat::Ordinaire,
            dec!(10),
            dec!(2.6),
            5,
            dec!(100),
        ),
    ];
    let a = codee(&lignes).unwrap();
    equilibree(&a);
    assert_eq!(
        a.lignes,
        vec![
            l(
                CHARGE,
                dec!(100),
                dec!(0),
                Some((7, VatLineRole::Base, 2, None))
            ),
            l(
                CHARGE_2,
                dec!(50),
                dec!(0),
                Some((7, VatLineRole::Base, 2, None))
            ),
            l(
                CHARGE,
                dec!(10),
                dec!(0),
                Some((5, VatLineRole::Base, 1, None))
            ),
            l(
                PREALABLE,
                dec!(0.26),
                dec!(0),
                Some((5, VatLineRole::Tax, 1, None))
            ),
            l(
                PREALABLE,
                dec!(12.15),
                dec!(0),
                Some((7, VatLineRole::Tax, 2, None))
            ),
            l(CREANCIERS, dec!(0), dec!(172.41), None),
        ]
    );
    assert!(a.roles.contains(&RoleEcritAchat::ImpotPrealable));
    assert!(!a.roles.contains(&RoleEcritAchat::TvaDue));
}

/// AC-7, mutation M6 — la part non déductible est une ligne ordinaire sur le
/// compte de charge de SA ligne, jamais ajoutée à la base.
#[test]
fn la_part_non_deductible_est_une_ligne_ordinaire_hors_base() {
    let mut l2 = ligne(
        2,
        FormeLigneAchat::Ordinaire,
        dec!(10),
        dec!(8.1),
        7,
        dec!(50),
    );
    l2.compte_charge = CHARGE_2;
    let a = codee(&[
        ligne(
            1,
            FormeLigneAchat::Ordinaire,
            dec!(100),
            dec!(8.1),
            7,
            dec!(50),
        ),
        l2,
    ])
    .unwrap();
    equilibree(&a);
    assert_eq!(
        a.lignes,
        vec![
            l(
                CHARGE,
                dec!(100),
                dec!(0),
                Some((7, VatLineRole::Base, 1, None))
            ),
            l(CHARGE, dec!(4.05), dec!(0), None),
            l(
                CHARGE_2,
                dec!(10),
                dec!(0),
                Some((7, VatLineRole::Base, 1, None))
            ),
            l(CHARGE_2, dec!(0.40), dec!(0), None),
            l(
                PREALABLE,
                dec!(4.46),
                dec!(0),
                Some((7, VatLineRole::Tax, 1, None))
            ),
            l(CREANCIERS, dec!(0), dec!(118.91), None),
        ]
    );
}

/// AC-7 — part déductible nulle : pas de ligne `tax`, la part non déductible
/// seule ; TVA nulle (0 saisi) : la base seule, aucune ligne à 0.
#[test]
fn une_part_nulle_n_est_jamais_ecrite() {
    let a = codee(&[ligne(
        1,
        FormeLigneAchat::Ordinaire,
        dec!(100),
        dec!(8.1),
        7,
        dec!(0),
    )])
    .unwrap();
    equilibree(&a);
    assert_eq!(a.lignes.len(), 3);
    assert!(!a.roles.contains(&RoleEcritAchat::ImpotPrealable));
    let mut zero = ligne(
        1,
        FormeLigneAchat::Ordinaire,
        dec!(100),
        dec!(8.1),
        7,
        dec!(100),
    );
    zero.ligne.tva_saisie = Some(dec!(0));
    let a = codee(&[zero]).unwrap();
    equilibree(&a);
    assert_eq!(
        a.lignes,
        vec![
            l(
                CHARGE,
                dec!(100),
                dec!(0),
                Some((7, VatLineRole::Base, 1, None))
            ),
            l(CREANCIERS, dec!(0), dec!(100), None),
        ]
    );
}

/// AC-8, mutations M4 et M7 — acquisition : trois lignes de groupe (base, `tax`
/// au débit de l'impôt préalable, `tax` au crédit de la TVA due), le créancier au
/// montant facturé, première ligne au crédit (AC-16).
#[test]
fn l_acquisition_porte_trois_lignes_de_groupe() {
    let a = codee(&[ligne(
        1,
        FormeLigneAchat::Acquisition,
        dec!(1000),
        dec!(0),
        9,
        dec!(100),
    )])
    .unwrap();
    equilibree(&a);
    assert_eq!(
        a.lignes,
        vec![
            l(
                CHARGE,
                dec!(1000),
                dec!(0),
                Some((9, VatLineRole::Base, 1, None))
            ),
            l(
                PREALABLE,
                dec!(81),
                dec!(0),
                Some((9, VatLineRole::Tax, 1, None))
            ),
            l(CREANCIERS, dec!(0), dec!(1000), None),
            l(DUE, dec!(0), dec!(81), Some((9, VatLineRole::Tax, 1, None))),
        ]
    );
    let premier_credit = a.lignes.iter().find(|l| l.credit > Decimal::ZERO).unwrap();
    assert_eq!(premier_credit.compte_id, CREANCIERS);
    assert!(a.roles.contains(&RoleEcritAchat::TvaDue));
    // Code à 50 % : la moitié déduite, l'autre à la charge.
    let a = codee(&[ligne(
        1,
        FormeLigneAchat::Acquisition,
        dec!(1000),
        dec!(0),
        9,
        dec!(50),
    )])
    .unwrap();
    equilibree(&a);
    assert!(a.lignes.contains(&l(CHARGE, dec!(40.50), dec!(0), None)));
    assert!(a.lignes.contains(&l(
        PREALABLE,
        dec!(40.50),
        dec!(0),
        Some((9, VatLineRole::Tax, 1, None))
    )));
}

/// AC-8 — acquisition sans taux à la date : refus nommé.
#[test]
fn l_acquisition_sans_taux_est_refusee() {
    let mut x = ligne(
        2,
        FormeLigneAchat::Acquisition,
        dec!(100),
        dec!(0),
        9,
        dec!(100),
    );
    x.code.as_mut().unwrap().taux_acquisition = None;
    assert_eq!(
        codee(&[x]),
        Err(RefusAchat::TauxAcquisitionAbsent {
            position: 2,
            code_id: 9
        })
    );
}

/// AC-9 — TVA seule : une ligne `tax` à base déclarée, sans ligne de base ; la
/// part non déductible sur le compte de charge.
#[test]
fn la_tva_seule_porte_sa_base_declaree() {
    let mut x = ligne(
        1,
        FormeLigneAchat::TvaSeule,
        dec!(81),
        dec!(0),
        7,
        dec!(100),
    );
    x.base_declaree = Some(dec!(1000));
    let a = codee(&[x]).unwrap();
    equilibree(&a);
    assert_eq!(
        a.lignes,
        vec![
            l(
                PREALABLE,
                dec!(81),
                dec!(0),
                Some((7, VatLineRole::Tax, 1, Some(dec!(1000))))
            ),
            l(CREANCIERS, dec!(0), dec!(81), None),
        ]
    );
}

/// AC-17 — comptes de TVA absents ou sans le rôle.
#[test]
fn les_comptes_de_tva_sont_juges() {
    let lignes = [ligne(
        1,
        FormeLigneAchat::Ordinaire,
        dec!(100),
        dec!(8.1),
        7,
        dec!(100),
    )];
    let avec = |c: ComptesAchat| {
        assembler_ecriture_achat(EntreeAchat {
            forme: FormeEcritureAchat::Codee,
            prices_include_vat: false,
            lignes: &lignes,
            comptes: c,
        })
    };
    assert_eq!(
        avec(ComptesAchat {
            impot_prealable: None,
            ..comptes()
        }),
        Err(RefusAchat::CompteTva {
            compte: CompteTvaAchat::ImpotPrealable,
            motif: MotifCompteTva::NonConfigure
        })
    );
    assert_eq!(
        avec(ComptesAchat {
            impot_prealable: Some((PREALABLE, false)),
            ..comptes()
        }),
        Err(RefusAchat::CompteTva {
            compte: CompteTvaAchat::ImpotPrealable,
            motif: MotifCompteTva::MauvaisRole
        })
    );
    let acq = [ligne(
        1,
        FormeLigneAchat::Acquisition,
        dec!(100),
        dec!(0),
        9,
        dec!(100),
    )];
    assert_eq!(
        assembler_ecriture_achat(EntreeAchat {
            forme: FormeEcritureAchat::Codee,
            prices_include_vat: false,
            lignes: &acq,
            comptes: ComptesAchat {
                tva_due: Some((DUE, false)),
                ..comptes()
            },
        }),
        Err(RefusAchat::CompteTva {
            compte: CompteTvaAchat::TvaDue,
            motif: MotifCompteTva::MauvaisRole
        })
    );
}

/// AC-10 — l'écriture actuelle : identique à celle d'avant l'Epic 85 (charges
/// par ligne, impôt préalable agrégé sans code, créanciers en dernier), rôle du
/// compte non jugé ; une acquisition et une TVA seule en charges ordinaires.
#[test]
fn l_ecriture_actuelle_est_inchangee() {
    let mut lignes = vec![
        ligne(
            1,
            FormeLigneAchat::Ordinaire,
            dec!(100.05),
            dec!(8.1),
            7,
            dec!(100),
        ),
        ligne(
            2,
            FormeLigneAchat::Ordinaire,
            dec!(10),
            dec!(2.6),
            5,
            dec!(100),
        ),
    ];
    let a = assembler_ecriture_achat(EntreeAchat {
        forme: FormeEcritureAchat::Actuelle(None),
        prices_include_vat: false,
        lignes: &lignes,
        comptes: ComptesAchat {
            impot_prealable: Some((PREALABLE, false)),
            ..comptes()
        },
    })
    .unwrap();
    assert_eq!(
        a.lignes,
        vec![
            l(CHARGE, dec!(100.05), dec!(0), None),
            l(CHARGE, dec!(10), dec!(0), None),
            l(PREALABLE, dec!(8.36), dec!(0), None),
            l(CREANCIERS, dec!(0), dec!(118.41), None),
        ]
    );
    lignes.push(ligne(
        3,
        FormeLigneAchat::Acquisition,
        dec!(500),
        dec!(0),
        9,
        dec!(100),
    ));
    let mut ts = ligne(
        4,
        FormeLigneAchat::TvaSeule,
        dec!(40),
        dec!(0),
        7,
        dec!(100),
    );
    ts.base_declaree = Some(dec!(500));
    lignes.push(ts);
    let a = assembler_ecriture_achat(EntreeAchat {
        forme: FormeEcritureAchat::Actuelle(Some(RaisonNonServi::Received { tdfn: false })),
        prices_include_vat: false,
        lignes: &lignes,
        comptes: comptes(),
    })
    .unwrap();
    equilibree(&a);
    assert!(a.lignes.iter().all(|l| l.vat.is_none()));
    assert_eq!(a.lignes[2], l(CHARGE, dec!(500), dec!(0), None));
    assert_eq!(a.lignes[3], l(CHARGE, dec!(40), dec!(0), None));
    assert_eq!(a.lignes[4], l(PREALABLE, dec!(8.36), dec!(0), None));
    assert_eq!(a.total, dec!(658.41));
}

/// AC-10, AC-15 — le verdict donne la forme, sans bras `_`.
#[test]
fn le_verdict_donne_la_forme() {
    assert_eq!(
        forme_ecriture_achat(ServiceDocumentsCodes::Servi),
        FormeEcritureAchat::Codee
    );
    assert_eq!(
        forme_ecriture_achat(ServiceDocumentsCodes::NonAssujetti),
        FormeEcritureAchat::Actuelle(None)
    );
    let recu_tdfn = RaisonNonServi::Received { tdfn: true };
    assert_eq!(
        forme_ecriture_achat(ServiceDocumentsCodes::NonServi(recu_tdfn)),
        FormeEcritureAchat::Actuelle(Some(recu_tdfn))
    );
    // Story 86-4a (AC-16) : TDFN ou forfait convenus.
    assert_eq!(
        forme_ecriture_achat(ServiceDocumentsCodes::ServiParTdfn),
        FormeEcritureAchat::Tdfn
    );
}

/// Story 86-4a (test 27, AC-16 à AC-18) — en TDFN, les trois formes de ligne :
/// rien ne se déduit (`non_deductible = tva`), aucune dette d'acquisition ;
/// aucun compte de TVA écrit ; l'écriture : une charge au brut par ligne (codée
/// en rôle `base` si la ligne porte un code), les créanciers, sans compte de TVA
/// requis (mutation 9).
#[test]
fn achat_tdfn_sans_impot_prealable_parts() {
    use kesh_core::accounting::purchase::{comptes_de_tva_ecrits, parts_de_ligne};
    let mut lignes = vec![
        ligne(
            1,
            FormeLigneAchat::Ordinaire,
            dec!(100),
            dec!(8.1),
            1,
            dec!(100),
        ),
        ligne(
            2,
            FormeLigneAchat::Acquisition,
            dec!(1000),
            dec!(0),
            4,
            dec!(100),
        ),
        ligne(
            3,
            FormeLigneAchat::TvaSeule,
            dec!(40),
            dec!(0),
            7,
            dec!(100),
        ),
    ];
    // Une ligne ordinaire sans code (admise en TDFN, AC-17).
    let mut sans_code = ligne(
        4,
        FormeLigneAchat::Ordinaire,
        dec!(50),
        dec!(8.1),
        9,
        dec!(100),
    );
    sans_code.code = None;
    lignes.push(sans_code);
    let attendus = [
        (dec!(100), dec!(8.10)),
        (dec!(1000), dec!(0)),
        (dec!(0), dec!(40)),
        (dec!(50), dec!(4.05)),
    ];
    let mut parts = Vec::new();
    for (l, (net, tva)) in lignes.iter().zip(attendus) {
        let p = parts_de_ligne(FormeEcritureAchat::Tdfn, false, l).unwrap();
        assert_eq!((p.net, p.tva), (net, tva), "ligne {}", l.position);
        assert_eq!(p.deductible, dec!(0));
        assert_eq!(p.non_deductible, tva);
        assert_eq!(p.impot_acquisition, dec!(0));
        assert_eq!(p.net + p.non_deductible, p.brut);
        parts.push(p);
    }
    assert_eq!(
        comptes_de_tva_ecrits(FormeEcritureAchat::Tdfn, &parts),
        (false, false)
    );
    let mut c = comptes();
    c.impot_prealable = None;
    c.tva_due = None;
    let a = assembler_ecriture_achat(EntreeAchat {
        forme: FormeEcritureAchat::Tdfn,
        prices_include_vat: false,
        lignes: &lignes,
        comptes: c,
    })
    .unwrap();
    equilibree(&a);
    assert_eq!(a.roles.len(), 1, "créanciers seuls : {:?}", a.roles);
    assert!(
        a.lignes
            .iter()
            .filter_map(|l| l.vat.as_ref())
            .all(|v| v.role == VatLineRole::Base)
    );
    assert_eq!(a.lignes[0].debit, dec!(108.10));
    assert!(a.lignes[0].vat.is_some());
    assert_eq!(a.lignes[1].debit, dec!(1000));
    assert_eq!(a.lignes[2].debit, dec!(40));
    assert_eq!(a.lignes[3].debit, dec!(54.05));
    assert!(
        a.lignes[3].vat.is_none(),
        "ligne sans code : charge non codée"
    );
    assert_eq!(a.total, dec!(1202.15));
    // Parité du créancier avec l'écriture actuelle (même pièce).
    let actuelle = assembler_ecriture_achat(EntreeAchat {
        forme: FormeEcritureAchat::Actuelle(None),
        prices_include_vat: false,
        lignes: &lignes,
        comptes: comptes(),
    })
    .unwrap();
    assert_eq!(actuelle.total, a.total);
}

/// Revue de code P1 (M1) — la règle pure des refus neufs, jugés avant
/// l'exercice : le rôle d'un compte que l'écriture codée écrira (jamais son
/// absence, ni le rôle d'un compte qu'elle n'écrit pas), le taux d'une
/// acquisition ; rien en écriture actuelle.
#[test]
fn les_refus_neufs_se_jugent_sans_ecrire() {
    let ordinaire = [ligne(
        1,
        FormeLigneAchat::Ordinaire,
        dec!(100),
        dec!(8.1),
        7,
        dec!(100),
    )];
    let mauvais = Some((PREALABLE, false));
    assert_eq!(
        controler_achat(FormeEcritureAchat::Codee, false, &ordinaire, mauvais, None),
        Err(RefusAchat::CompteTva {
            compte: CompteTvaAchat::ImpotPrealable,
            motif: MotifCompteTva::MauvaisRole
        })
    );
    // Absent : non jugé ici (`CONFIGURATION_REQUIRED` garde sa place).
    assert_eq!(
        controler_achat(FormeEcritureAchat::Codee, false, &ordinaire, None, None),
        Ok(())
    );
    // Écriture actuelle : le rôle n'est pas jugé.
    assert_eq!(
        controler_achat(
            FormeEcritureAchat::Actuelle(None),
            false,
            &ordinaire,
            mauvais,
            None
        ),
        Ok(())
    );
    // Part déductible nulle : l'impôt préalable n'est pas écrit, pas jugé.
    let nul = [ligne(
        1,
        FormeLigneAchat::Ordinaire,
        dec!(100),
        dec!(8.1),
        7,
        dec!(0),
    )];
    assert_eq!(
        controler_achat(FormeEcritureAchat::Codee, false, &nul, mauvais, None),
        Ok(())
    );
    // Acquisition : la TVA due au mauvais rôle, puis le taux absent.
    let acq = [ligne(
        1,
        FormeLigneAchat::Acquisition,
        dec!(100),
        dec!(0),
        9,
        dec!(100),
    )];
    assert_eq!(
        controler_achat(
            FormeEcritureAchat::Codee,
            false,
            &acq,
            Some((PREALABLE, true)),
            Some((DUE, false))
        ),
        Err(RefusAchat::CompteTva {
            compte: CompteTvaAchat::TvaDue,
            motif: MotifCompteTva::MauvaisRole
        })
    );
    // Revue de code P2, LOW-1 : l'impôt préalable écrit est ABSENT et la TVA
    // due au mauvais rôle — l'absence garde la priorité de l'assembleur
    // (`CONFIGURATION_REQUIRED` à l'assemblage), le rôle n'est pas jugé avant.
    assert_eq!(
        controler_achat(
            FormeEcritureAchat::Codee,
            false,
            &acq,
            None,
            Some((DUE, false))
        ),
        Ok(())
    );
    let mut sans_taux = acq;
    sans_taux[0].code.as_mut().unwrap().taux_acquisition = None;
    assert_eq!(
        controler_achat(FormeEcritureAchat::Codee, false, &sans_taux, None, None),
        Err(RefusAchat::TauxAcquisitionAbsent {
            position: 1,
            code_id: 9
        })
    );
}
