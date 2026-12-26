//! Tests du calcul pur du transfert (Story 87-2a, AC-1 à AC-5). Fixtures
//! fictives ; aucun code du jeu suisse n'est nommé (codes 1, 2, 3).

use super::*;
use rust_decimal_macros::dec;

const DIF: i64 = 22;

fn impose(code_id: i64, impot: Decimal, base: Decimal) -> ResteImpose {
    ResteImpose {
        code_id,
        compte_differe_id: DIF,
        impot,
        base,
    }
}

fn entree(
    imposes: Vec<ResteImpose>,
    sans_impot: Vec<ResteSansImpot>,
    regle: Decimal,
    du_avant: Decimal,
    issue: Issue,
) -> EntreeTransfert {
    EntreeTransfert {
        cote: Cote::Vente,
        imposes,
        sans_impot,
        regle,
        du_avant,
        issue,
    }
}

/// Applique les parts d'un transfert aux restes (ce que fait le grand livre).
fn appliquer(imposes: &mut [ResteImpose], sans: &mut [ResteSansImpot], t: &Transfert) {
    for p in &t.parts_imposees {
        let r = imposes.iter_mut().find(|r| r.code_id == p.code_id).unwrap();
        r.impot -= p.impot;
        r.base -= p.base;
    }
    for p in &t.parts_sans_impot {
        let r = sans.iter_mut().find(|r| r.code_id == p.code_id).unwrap();
        r.base -= p.base;
    }
}

/// Deux codes (8,1 % et 2,6 %), deux règlements de 40 % puis 60 % : parts
/// arrondies, puis reste exact ; la somme des parts égale le différé initial.
#[test]
fn deux_reglements_40_puis_60_soldent_le_differe_au_centime() {
    // Facture : 101.00 à 8,1 % (8.18) et 50.00 à 2,6 % (1.30) → TTC 160.48.
    let mut imposes = vec![
        impose(1, dec!(8.18), dec!(101.00)),
        impose(2, dec!(1.30), dec!(50.00)),
    ];
    let initiaux = imposes.clone();
    let ttc = dec!(160.48);
    let premier = dec!(64.19);
    let t1 = calculer_transfert(&entree(
        imposes.clone(),
        vec![],
        premier,
        ttc,
        Issue::Encaissee,
    ))
    .unwrap();
    // 8.18 × 64.19 / 160.48 = 3.2719… → 3.27 ; 101 × … = 40.399… → 40.40.
    assert_eq!(
        t1.parts_imposees,
        vec![
            PartImposee {
                code_id: 1,
                compte_differe_id: DIF,
                impot: dec!(3.27),
                base: dec!(40.40)
            },
            PartImposee {
                code_id: 2,
                compte_differe_id: DIF,
                impot: dec!(0.52),
                base: dec!(20.00)
            },
        ]
    );
    appliquer(&mut imposes, &mut [], &t1);
    let t2 = calculer_transfert(&entree(
        imposes.clone(),
        vec![],
        ttc - premier,
        ttc - premier,
        Issue::Encaissee,
    ))
    .unwrap();
    // Le dernier écrit le reste exact.
    for (p, r) in t2.parts_imposees.iter().zip(&imposes) {
        assert_eq!((p.impot, p.base), (r.impot, r.base));
    }
    for (i, init) in initiaux.iter().enumerate() {
        assert_eq!(
            t1.parts_imposees[i].impot + t2.parts_imposees[i].impot,
            init.impot
        );
        assert_eq!(
            t1.parts_imposees[i].base + t2.parts_imposees[i].base,
            init.base
        );
    }
}

/// La borne `R − 0.01` (M1) : impôt restant 0.02, règlement des trois quarts
/// du reste dû (0.30 sur 0.40) — la part brute 0.015 s'arrondit à 0.02 (= R), la
/// borne la ramène à 0.01 ; le dernier écrit 0.01 d'impôt et une base non nulle.
#[test]
fn la_borne_laisse_un_centime_au_dernier_reglement() {
    let r = vec![impose(1, dec!(0.02), dec!(0.25))];
    let t = calculer_transfert(&entree(
        r.clone(),
        vec![],
        dec!(0.30),
        dec!(0.40),
        Issue::Encaissee,
    ))
    .unwrap();
    assert_eq!(t.parts_imposees[0].impot, dec!(0.01));
    assert_eq!(t.parts_imposees[0].base, dec!(0.19));
    let mut reste = r;
    appliquer(&mut reste, &mut [], &t);
    let dernier = calculer_transfert(&entree(
        reste,
        vec![],
        dec!(0.10),
        dec!(0.10),
        Issue::Encaissee,
    ))
    .unwrap();
    assert_eq!(dernier.parts_imposees[0].impot, dec!(0.01));
    assert_eq!(dernier.parts_imposees[0].base, dec!(0.06));
}

/// Le prorata du **reste** et non du différé initial (M2) : TTC 10.00, impôt
/// 0.74, trois règlements de 3.33, 3.33, 3.34 → 0.25 / 0.24 / 0.25 (le prorata
/// du différé initial rendrait 0.25 / 0.25 / 0.24).
#[test]
fn le_prorata_porte_sur_le_reste() {
    let mut r = vec![impose(1, dec!(0.74), dec!(9.26))];
    let mut du = dec!(10.00);
    let mut impots = Vec::new();
    for regle in [dec!(3.33), dec!(3.33), dec!(3.34)] {
        let t =
            calculer_transfert(&entree(r.clone(), vec![], regle, du, Issue::Encaissee)).unwrap();
        impots.push(t.parts_imposees[0].impot);
        appliquer(&mut r, &mut [], &t);
        du -= regle;
    }
    assert_eq!(impots, vec![dec!(0.25), dec!(0.24), dec!(0.25)]);
    assert_eq!(r[0].impot, Decimal::ZERO);
    assert_eq!(r[0].base, Decimal::ZERO);
}

/// Un très petit règlement (impôt arrondi à zéro) : aucune part, reste intact.
#[test]
fn un_tres_petit_reglement_ne_transfere_rien() {
    let t = calculer_transfert(&entree(
        vec![impose(1, dec!(8.10), dec!(100))],
        vec![],
        dec!(0.05),
        dec!(108.10),
        Issue::Encaissee,
    ))
    .unwrap();
    // 8.10 × 0.05 / 108.10 = 0.0037 → 0.00 : impôt nul, donc aucune part.
    assert!(t.est_vide(), "{t:?}");
}

/// Un reste nul (lignes présentes, soldées), dernier règlement ou non : un
/// transfert sans part, sans incohérence (AC-7).
#[test]
fn un_reste_nul_ne_donne_aucune_part() {
    for (regle, du) in [(dec!(5), dec!(10)), (dec!(10), dec!(10))] {
        let t = calculer_transfert(&entree(
            vec![impose(1, Decimal::ZERO, Decimal::ZERO)],
            vec![ResteSansImpot {
                code_id: 3,
                compte_id: 30,
                base: Decimal::ZERO,
            }],
            regle,
            du,
            Issue::Encaissee,
        ))
        .unwrap();
        assert!(t.est_vide());
        assert_eq!(t.issue, Issue::Encaissee);
    }
}

/// Code sans impôt : part de base au prorata, reste exact au dernier ;
/// `Eteinte` → aucune part sans impôt (les parts imposées valent le reste).
#[test]
fn le_code_sans_impot_se_reclasse_au_prorata_et_s_eteint_sans_rien() {
    let sans = vec![ResteSansImpot {
        code_id: 3,
        compte_id: 30,
        base: dec!(30.00),
    }];
    let t = calculer_transfert(&entree(
        vec![],
        sans.clone(),
        dec!(10),
        dec!(30),
        Issue::Encaissee,
    ))
    .unwrap();
    assert_eq!(
        t.parts_sans_impot,
        vec![PartSansImpot {
            code_id: 3,
            compte_id: 30,
            base: dec!(10.00)
        }]
    );
    let dernier = calculer_transfert(&entree(
        vec![],
        vec![ResteSansImpot {
            code_id: 3,
            compte_id: 30,
            base: dec!(20.00),
        }],
        dec!(20),
        dec!(20),
        Issue::Encaissee,
    ))
    .unwrap();
    assert_eq!(dernier.parts_sans_impot[0].base, dec!(20.00));
    let eteinte = calculer_transfert(&entree(
        vec![impose(1, dec!(1.62), dec!(20))],
        sans,
        dec!(51.62),
        dec!(51.62),
        Issue::Eteinte,
    ))
    .unwrap();
    assert!(eteinte.parts_sans_impot.is_empty());
    assert_eq!(eteinte.issue, Issue::Eteinte);
    assert_eq!(
        (
            eteinte.parts_imposees[0].impot,
            eteinte.parts_imposees[0].base
        ),
        (dec!(1.62), dec!(20))
    );
}

/// Les entrées hors contrat : `Eteinte` sans être le dernier, `regle > du_avant`,
/// `regle ≤ 0`.
#[test]
fn les_entrees_hors_contrat_sont_refusees() {
    let r = || vec![impose(1, dec!(8.10), dec!(100))];
    for (regle, du, issue) in [
        (dec!(5), dec!(10), Issue::Eteinte),
        (dec!(11), dec!(10), Issue::Encaissee),
        (dec!(0), dec!(10), Issue::Encaissee),
        (dec!(-1), dec!(10), Issue::Encaissee),
    ] {
        assert!(
            matches!(
                calculer_transfert(&entree(r(), vec![], regle, du, issue)),
                Err(IncoherenceDiffere::Entree(_))
            ),
            "{regle} / {du} / {issue:?}"
        );
    }
}

/// Les trois incohérences du calcul pur : reste négatif, impôt sans base et
/// base sans impôt au dernier règlement.
#[test]
fn les_incoherences_du_calcul_pur() {
    let cas = [
        (
            impose(1, dec!(-0.10), dec!(10)),
            dec!(5),
            MotifIncoherence::NegativeRemaining,
        ),
        (
            impose(1, dec!(0.10), dec!(-10)),
            dec!(10),
            MotifIncoherence::NegativeRemaining,
        ),
        (
            impose(1, dec!(0.10), Decimal::ZERO),
            dec!(10),
            MotifIncoherence::TaxWithoutBase,
        ),
        (
            impose(1, Decimal::ZERO, dec!(10)),
            dec!(10),
            MotifIncoherence::BaseWithoutTax,
        ),
    ];
    for (r, regle, motif) in cas {
        let attendu = IncoherenceDiffere::Reste {
            code_id: 1,
            impot: r.impot,
            base: r.base,
            motif,
        };
        assert_eq!(
            calculer_transfert(&entree(vec![r], vec![], regle, dec!(10), Issue::Encaissee)),
            Err(attendu)
        );
    }
    // Une base sans impôt négative.
    assert!(matches!(
        calculer_transfert(&entree(
            vec![],
            vec![ResteSansImpot {
                code_id: 3,
                compte_id: 30,
                base: dec!(-1)
            }],
            dec!(1),
            dec!(10),
            Issue::Encaissee
        )),
        Err(IncoherenceDiffere::Reste {
            motif: MotifIncoherence::NegativeRemaining,
            ..
        })
    ));
    // Impôt sans base AVANT le dernier : pas d'incohérence, aucune part (la base
    // bornée vaut zéro).
    let t = calculer_transfert(&entree(
        vec![impose(1, dec!(0.10), Decimal::ZERO)],
        vec![],
        dec!(5),
        dec!(10),
        Issue::Encaissee,
    ))
    .unwrap();
    assert!(t.est_vide());
}

/// Côté achat : même calcul, montants positifs dans le sens du côté.
#[test]
fn le_cote_achat_suit_le_meme_calcul() {
    let mut e = entree(
        vec![impose(1, dec!(8.10), dec!(100))],
        vec![],
        dec!(54.05),
        dec!(108.10),
        Issue::Encaissee,
    );
    e.cote = Cote::Achat;
    let t = calculer_transfert(&e).unwrap();
    assert_eq!(t.parts_imposees[0].impot, dec!(4.05));
    assert_eq!(t.parts_imposees[0].base, dec!(50.00));
}

/// Les valeurs exposées des motifs et des côtés.
#[test]
fn les_valeurs_exposees() {
    assert_eq!(
        MotifIncoherence::NegativeRemaining.as_str(),
        "negative_remaining"
    );
    assert_eq!(
        MotifIncoherence::TaxWithoutBase.as_str(),
        "tax_without_base"
    );
    assert_eq!(
        MotifIncoherence::BaseWithoutTax.as_str(),
        "base_without_tax"
    );
    assert_eq!(
        MotifIncoherence::SeveralDeferredAccounts.as_str(),
        "several_deferred_accounts"
    );
    assert_eq!(MotifIncoherence::WrongSide.as_str(), "wrong_side");
    assert_eq!(
        MotifIncoherence::GroupedSettlement.as_str(),
        "grouped_settlement"
    );
    assert_eq!(Cote::Vente.as_str(), "sale");
    assert_eq!(Issue::Eteinte.as_str(), "extinguished");
}

/// `au_centime` : l'échelle du centime, sans changer la valeur ; une valeur sous
/// le centime reste exacte.
#[test]
fn au_centime_ramene_l_echelle_sans_changer_la_valeur() {
    assert_eq!(au_centime(dec!(40)).to_string(), "40.00");
    assert_eq!(au_centime(dec!(2.2300)).to_string(), "2.23");
    assert_eq!(au_centime(dec!(0.0040)).to_string(), "0.0040");
    assert_eq!(au_centime(dec!(-3.1)).to_string(), "-3.10");
}
