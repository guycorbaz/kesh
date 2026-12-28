//! Story 86-3 (AC-9) — tests du calcul des parts des activités (bornes de la
//! décision Q-3-1 nommées une à une).

use rust_decimal_macros::dec;

use super::*;
use crate::accounting::vat_codes::{VatCodeKind, VatMethod};
use crate::accounting::vat_form::{
    CHIFFRE_A_L_ETRANGER, CHIFFRE_AUTRES_FONDS, CHIFFRE_DIMINUTIONS, CHIFFRE_DIVERS,
    CHIFFRE_EXCLUES, CHIFFRE_EXONEREES, CHIFFRE_OPTION, CHIFFRE_PROCEDURE_DE_DECLARATION,
    CHIFFRE_SUBVENTIONS,
};

const A: i64 = 1;
const B: i64 = 2;
const C: i64 = 3;

fn act(a: i64, annee: i32, credit: Decimal) -> LigneDActivite {
    LigneDActivite {
        nature: NatureDeLigne::Activite,
        activity_id: Some(a),
        annee,
        debit: Decimal::ZERO,
        credit,
    }
}

fn exo(a: Option<i64>, annee: i32, credit: Decimal) -> LigneDActivite {
    LigneDActivite {
        nature: NatureDeLigne::Exoneree,
        activity_id: a,
        annee,
        debit: Decimal::ZERO,
        credit,
    }
}

fn proc_decl(annee: i32, credit: Decimal) -> LigneDActivite {
    LigneDActivite {
        nature: NatureDeLigne::ProcedureDeDeclaration,
        activity_id: None,
        annee,
        debit: Decimal::ZERO,
        credit,
    }
}

/// Les années `du ..= au`, toutes de méthode `m`, closes jusqu'à `close_jusqu_a`.
fn annees(du: i32, au: i32, m: Option<VatMethod>, close_jusqu_a: i32) -> Vec<AnneeDActivites> {
    (du..=au)
        .map(|annee| AnneeDActivites {
            annee,
            methode: m,
            close: annee <= close_jusqu_a,
        })
        .collect()
}

fn tdfn(du: i32, au: i32, close_jusqu_a: i32) -> Vec<AnneeDActivites> {
    annees(du, au, Some(VatMethod::NetTaxRate), close_jusqu_a)
}

fn taux(a: i64, method: VatMethod, own_rate: bool, rate: Decimal) -> TauxDeLAnnee {
    TauxDeLAnnee {
        activity_id: a,
        method,
        own_rate,
        rate,
    }
}

fn propre(a: i64, rate: Decimal) -> TauxDeLAnnee {
    taux(a, VatMethod::NetTaxRate, true, rate)
}

/// Les mêmes chiffres de `a` et `b` chaque année de 2023 à 2026.
fn par_annee(a: Decimal, b: Decimal) -> Vec<LigneDActivite> {
    (2023..=2026)
        .flat_map(|y| [act(A, y, a), act(B, y, b)])
        .collect()
}

/// Égalité `Σ chiffres des activités + non ventilé + procédure de déclaration = total`.
fn somme_egale_total(p: &PartsDeLAnnee) {
    for (i, t) in p.annees_du_tableau.iter().enumerate() {
        let s: Decimal = p.parts.iter().map(|a| a.par_annee[i].chiffre).sum();
        assert_eq!(
            s + t.chiffre_exonere_non_ventile + t.chiffre_procedure_declaration,
            t.total,
            "année {}",
            t.annee
        );
    }
}

fn depassement(a: i64, premiere: i32, des: i32) -> AvertissementDePart {
    AvertissementDePart::DepassementRegulier {
        activity_id: a,
        premiere,
        derniere: des - 1,
        des,
    }
}

fn caduc(a: i64, premiere: i32, des: i32) -> AvertissementDePart {
    AvertissementDePart::TauxCaduc {
        activity_id: a,
        premiere,
        derniere: des - 1,
        caduc_des: des,
    }
}

// --- constantes (règle 8) ---------------------------------------------------

#[test]
fn constantes_lues_du_droit() {
    assert_eq!(seuil_pct(), Decimal::from(SEUIL_PART_ACTIVITE_PCT));
    assert_eq!(i64::from(periodes()), i64::from(PERIODES_AVANT_CADUCITE));
}

// --- nature des lignes (règle 1) -------------------------------------------

#[test]
fn nature_par_genre_chiffre_et_activite() {
    assert_eq!(
        nature_de_la_ligne(VatCodeKind::Sale, None, true),
        Some(NatureDeLigne::Activite)
    );
    assert_eq!(
        nature_de_la_ligne(VatCodeKind::Sale, Some(CHIFFRE_EXONEREES), false),
        Some(NatureDeLigne::Exoneree)
    );
    assert_eq!(
        nature_de_la_ligne(
            VatCodeKind::Sale,
            Some(CHIFFRE_PROCEDURE_DE_DECLARATION),
            false
        ),
        Some(NatureDeLigne::ProcedureDeDeclaration)
    );
    for chiffre in [
        CHIFFRE_A_L_ETRANGER,
        CHIFFRE_EXCLUES,
        CHIFFRE_OPTION,
        CHIFFRE_DIMINUTIONS,
        CHIFFRE_DIVERS,
        CHIFFRE_SUBVENTIONS,
        CHIFFRE_AUTRES_FONDS,
    ] {
        assert_eq!(
            nature_de_la_ligne(VatCodeKind::Sale, Some(chiffre), false),
            None,
            "{chiffre}"
        );
    }
    assert_eq!(nature_de_la_ligne(VatCodeKind::Sale, None, false), None);
    assert_eq!(
        nature_de_la_ligne(VatCodeKind::Purchase, Some(CHIFFRE_EXONEREES), false),
        None
    );
}

// --- parts ------------------------------------------------------------------

#[test]
fn deux_activites_95_5_parts_sans_avertissement() {
    let p = calculer_parts(
        2025,
        &tdfn(2022, 2025, 2025),
        &par_annee(dec!(95), dec!(5)),
        &[
            propre(A, dec!(6.2)),
            taux(B, VatMethod::NetTaxRate, false, dec!(4.3)),
        ],
        &[A, B],
    );
    assert_eq!(
        p.annees_du_tableau
            .iter()
            .map(|t| t.annee)
            .collect::<Vec<_>>(),
        vec![2023, 2024, 2025]
    );
    assert_eq!(p.parts[0].par_annee[0].part_pct, Some(dec!(95)));
    assert_eq!(p.parts[1].par_annee[2].part_pct, Some(dec!(5)));
    assert!(p.avertissements.is_empty());
    somme_egale_total(&p);
}

#[test]
fn diminution_et_contre_passation() {
    let mut lignes = vec![act(A, 2025, dec!(100))];
    lignes.push(LigneDActivite {
        debit: dec!(30),
        credit: Decimal::ZERO,
        ..act(A, 2025, Decimal::ZERO)
    });
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &lignes, &[], &[A]);
    assert_eq!(p.parts[0].par_annee[2].chiffre, dec!(70));
    // Contre-passation : la même ligne au débit l'annule.
    lignes.push(LigneDActivite {
        debit: dec!(70),
        credit: Decimal::ZERO,
        ..act(A, 2025, Decimal::ZERO)
    });
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &lignes, &[], &[A]);
    assert_eq!(p.parts[0].par_annee[2].chiffre, Decimal::ZERO);
    assert_eq!(p.parts[0].par_annee[2].part_pct, None);
}

#[test]
fn total_nul_ou_negatif_part_none() {
    let lignes = vec![LigneDActivite {
        debit: dec!(10),
        credit: Decimal::ZERO,
        ..act(A, 2025, Decimal::ZERO)
    }];
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &lignes, &[], &[A]);
    assert!(p.parts[0].par_annee.iter().all(|x| x.part_pct.is_none()));
    assert!(p.avertissements.is_empty());
}

#[test]
fn activite_inactive_avec_chiffre_listee() {
    // C n'est pas dans `activites` mais porte une ligne : listée après les demandées.
    let lignes = vec![act(A, 2025, dec!(50)), act(C, 2025, dec!(50))];
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &lignes, &[], &[A]);
    assert_eq!(
        p.parts.iter().map(|x| x.activity_id).collect::<Vec<_>>(),
        vec![A, C]
    );
}

// --- base ---------------------------------------------------------------------

/// A à 10,5 % trois années closes, sans taux propre.
fn a_a_10_5() -> Vec<LigneDActivite> {
    par_annee(dec!(10.5), dec!(89.5))
}

#[test]
fn une_exportation_entre_au_total() {
    // Sonde : sans exportation, A est au-delà → dépassement régulier.
    let sans = calculer_parts(2025, &tdfn(2023, 2025, 2025), &a_a_10_5(), &[], &[A, B]);
    assert!(sans.avertissements.contains(&depassement(A, 2023, 2026)));
    let mut l = a_a_10_5();
    l.extend((2023..=2025).map(|y| exo(None, y, dec!(10))));
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &l, &[], &[A, B]);
    assert!(!p.avertissements.iter().any(|w| matches!(w,
        AvertissementDePart::DepassementRegulier { activity_id, .. } if *activity_id == A)));
    let t = &p.annees_du_tableau[0];
    assert_eq!(
        (t.chiffre_exonere, t.chiffre_exonere_non_ventile, t.total),
        (dec!(10), dec!(10), dec!(110))
    );
    somme_egale_total(&p);
}

#[test]
fn un_transfert_225_entre_au_total() {
    let mut l = a_a_10_5();
    l.extend((2023..=2025).map(|y| proc_decl(y, dec!(10))));
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &l, &[], &[A, B]);
    assert!(!p.avertissements.contains(&depassement(A, 2023, 2026)));
    assert_eq!(
        p.annees_du_tableau[0].chiffre_procedure_declaration,
        dec!(10)
    );
    assert_eq!(p.annees_du_tableau[0].total, dec!(110));
    somme_egale_total(&p);
}

#[test]
fn une_prestation_exclue_n_entre_pas() {
    // L'appelant ne passe que les lignes classées par `nature_de_la_ligne` : une ligne au
    // chiffre des prestations exclues n'a pas de nature, la part ne change pas.
    assert_eq!(
        nature_de_la_ligne(VatCodeKind::Sale, Some(CHIFFRE_EXCLUES), false),
        None
    );
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &a_a_10_5(), &[], &[A, B]);
    assert_eq!(p.parts[0].par_annee[0].part_pct, Some(dec!(10.5)));
}

#[test]
fn exportation_rattachee_au_chiffre_de_son_activite() {
    let l = vec![act(A, 2025, dec!(90)), exo(Some(A), 2025, dec!(10))];
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &l, &[], &[A]);
    let t = &p.annees_du_tableau[2];
    assert_eq!(p.parts[0].par_annee[2].chiffre, dec!(100));
    assert_eq!(
        (t.chiffre_exonere, t.chiffre_exonere_non_ventile),
        (dec!(10), dec!(0))
    );
    assert_eq!(t.chiffre_activites, dec!(90));
    somme_egale_total(&p);
    // Sonde : sans activité → au non ventilé, pas au chiffre de A.
    let l = vec![act(A, 2025, dec!(90)), exo(None, 2025, dec!(10))];
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &l, &[], &[A]);
    assert_eq!(p.parts[0].par_annee[2].chiffre, dec!(90));
    assert_eq!(p.annees_du_tableau[2].chiffre_exonere_non_ventile, dec!(10));
}

#[test]
fn exportations_rattachees_portent_au_dela_du_seuil() {
    // A : 9 de ventes imposables + 3 d'exportations rattachées sur 100 → 12 %.
    let lignes = |rattachee: bool| -> Vec<LigneDActivite> {
        (2023..=2025)
            .flat_map(|y| {
                [
                    act(A, y, dec!(9)),
                    act(B, y, dec!(88)),
                    exo(rattachee.then_some(A), y, dec!(3)),
                ]
            })
            .collect()
    };
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &lignes(true), &[], &[A, B]);
    assert!(p.avertissements.contains(&depassement(A, 2023, 2026)));
    somme_egale_total(&p);
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &lignes(false), &[], &[A, B]);
    assert!(!p.avertissements.contains(&depassement(A, 2023, 2026)));
}

// --- seuil -----------------------------------------------------------------------

fn depasse_a(part_a: Decimal) -> bool {
    let p = calculer_parts(
        2025,
        &tdfn(2023, 2025, 2025),
        &par_annee(part_a, dec!(100) - part_a),
        &[],
        &[A, B],
    );
    p.avertissements.contains(&depassement(A, 2023, 2026))
}

fn caduc_a(part_a: Decimal) -> bool {
    let p = calculer_parts(
        2025,
        &tdfn(2023, 2025, 2025),
        &par_annee(part_a, dec!(100) - part_a),
        &[propre(A, dec!(6.2)), propre(B, dec!(4.3))],
        &[A, B],
    );
    p.avertissements.contains(&caduc(A, 2023, 2026))
}

#[test]
fn bornes_du_seuil() {
    assert!(!depasse_a(dec!(9.99)));
    assert!(caduc_a(dec!(9.99)));
    assert!(!depasse_a(dec!(10.00)), "exactement 10 % ne dépasse pas");
    assert!(caduc_a(dec!(10.00)), "exactement 10 % est sous le seuil");
    assert!(depasse_a(dec!(10.01)));
    assert!(!caduc_a(dec!(10.01)));
    assert!(
        depasse_a(dec!(10.004)),
        "comparaison exacte, non sur la part arrondie"
    );
}

// --- durée -------------------------------------------------------------------------

#[test]
fn deux_annees_rien_trois_annees_avertissement() {
    // Au-delà en 2024 et 2025 seulement.
    let mut l = vec![act(A, 2023, dec!(5)), act(B, 2023, dec!(95))];
    l.extend((2024..=2025).flat_map(|y| [act(A, y, dec!(20)), act(B, y, dec!(80))]));
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &l, &[], &[A, B]);
    assert!(!p.avertissements.contains(&depassement(A, 2023, 2026)));
    // Trois années.
    let p = calculer_parts(
        2025,
        &tdfn(2023, 2025, 2025),
        &par_annee(dec!(20), dec!(80)),
        &[],
        &[A, B],
    );
    assert!(p.avertissements.contains(&depassement(A, 2023, 2026)));
    // Taux propre sous le seuil deux années seulement : rien ; trois : caduc.
    let mut l = vec![act(A, 2023, dec!(20)), act(B, 2023, dec!(80))];
    l.extend((2024..=2025).flat_map(|y| [act(A, y, dec!(5)), act(B, y, dec!(95))]));
    let t = [propre(A, dec!(6.2)), propre(B, dec!(4.3))];
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &l, &t, &[A, B]);
    assert!(!p.avertissements.contains(&caduc(A, 2023, 2026)));
    let p = calculer_parts(
        2025,
        &tdfn(2023, 2025, 2025),
        &par_annee(dec!(5), dec!(95)),
        &t,
        &[A, B],
    );
    assert!(p.avertissements.contains(&caduc(A, 2023, 2026)));
}

// --- taux propre ----------------------------------------------------------------------

#[test]
fn taux_propre_et_depassement() {
    let l = par_annee(dec!(30), dec!(70));
    let an = tdfn(2023, 2025, 2025);
    let avec = |t: &[TauxDeLAnnee]| calculer_parts(2025, &an, &l, t, &[A, B]);
    assert!(
        !avec(&[propre(A, dec!(6.2))])
            .avertissements
            .contains(&depassement(A, 2023, 2026))
    );
    assert!(
        avec(&[])
            .avertissements
            .contains(&depassement(A, 2023, 2026))
    );
    assert!(
        avec(&[taux(A, VatMethod::NetTaxRate, false, dec!(6.2))])
            .avertissements
            .contains(&depassement(A, 2023, 2026))
    );
    assert!(
        avec(&[taux(A, VatMethod::FlatRate, true, dec!(6.2))])
            .avertissements
            .contains(&depassement(A, 2023, 2026)),
        "un taux d'une autre méthode n'est pas le taux TDFN"
    );
}

#[test]
fn sous_le_seuil_sans_taux_propre_jamais_caduc() {
    let p = calculer_parts(
        2025,
        &tdfn(2023, 2025, 2025),
        &par_annee(dec!(5), dec!(95)),
        &[taux(A, VatMethod::NetTaxRate, false, dec!(6.2))],
        &[A, B],
    );
    assert!(
        !p.avertissements
            .iter()
            .any(|w| matches!(w, AvertissementDePart::TauxCaduc { .. }))
    );
}

#[test]
fn meme_taux_additionne() {
    // A et C à 6 % chacune, B le reste ; A et C au même taux : somme 12 % → pas caduc.
    let l: Vec<LigneDActivite> = (2023..=2025)
        .flat_map(|y| [act(A, y, dec!(6)), act(C, y, dec!(6)), act(B, y, dec!(88))])
        .collect();
    let an = tdfn(2023, 2025, 2025);
    let meme = [
        propre(A, dec!(6.2)),
        propre(C, dec!(6.2)),
        propre(B, dec!(4.3)),
    ];
    let p = calculer_parts(2025, &an, &l, &meme, &[A, B, C]);
    assert!(!p.avertissements.contains(&caduc(A, 2023, 2026)));
    // Sonde : taux différents → caduc.
    let diff = [
        propre(A, dec!(6.2)),
        propre(C, dec!(2.1)),
        propre(B, dec!(4.3)),
    ];
    let p = calculer_parts(2025, &an, &l, &diff, &[A, B, C]);
    assert!(p.avertissements.contains(&caduc(A, 2023, 2026)));
    // Somme sous le seuil chaque année → caduc.
    let l: Vec<LigneDActivite> = (2023..=2025)
        .flat_map(|y| [act(A, y, dec!(4)), act(C, y, dec!(4)), act(B, y, dec!(92))])
        .collect();
    let p = calculer_parts(2025, &an, &l, &meme, &[A, B, C]);
    assert!(p.avertissements.contains(&caduc(A, 2023, 2026)));
}

fn caduc_avec(l: &[LigneDActivite], t: &[TauxDeLAnnee]) -> bool {
    calculer_parts(2025, &tdfn(2023, 2025, 2025), l, t, &[A, B, C])
        .avertissements
        .contains(&caduc(A, 2023, 2026))
}

fn base_a_5() -> Vec<LigneDActivite> {
    (2023..=2025)
        .flat_map(|y| [act(A, y, dec!(5)), act(B, y, dec!(85))])
        .collect()
}

#[allow(non_snake_case)]
fn T() -> [TauxDeLAnnee; 2] {
    [propre(A, dec!(6.2)), propre(B, dec!(4.3))]
}

#[test]
fn majorant_exportation_non_ventilee() {
    // A à 5, B à 85, non ventilé 10 en 2024 : A + 10 = 15 > 10 % de 100 → pas caduc.
    let mut l = base_a_5();
    l.extend([
        exo(None, 2023, dec!(10)),
        exo(None, 2024, dec!(10)),
        exo(None, 2025, dec!(10)),
    ]);
    assert!(!caduc_avec(&l, &T()));
    // Le même chiffre rattaché à B (taux différent) → caduc (certain).
    let mut l = base_a_5();
    l.extend((2023..=2025).map(|y| exo(Some(B), y, dec!(10))));
    assert!(caduc_avec(&l, &T()));
    // Non ventilé trop faible (A + 4 = 9 ≤ 10) → caduc, l'avertissement dû n'est pas tu.
    let mut l = base_a_5();
    l.extend((2023..=2025).flat_map(|y| [exo(None, y, dec!(4)), act(B, y, dec!(6))]));
    assert!(caduc_avec(&l, &T()));
}

#[test]
fn majorant_borne_exacte_et_solde_negatif() {
    // A 5 + non ventilé 5 = 10 sur un total de 100 : exactement le seuil → caduc.
    let l: Vec<LigneDActivite> = (2023..=2025)
        .flat_map(|y| {
            [
                act(A, y, dec!(5)),
                act(B, y, dec!(90)),
                exo(None, y, dec!(5)),
            ]
        })
        .collect();
    assert!(caduc_avec(&l, &T()));
    // Un centime de plus au non ventilé (et au total) → pas caduc.
    let l: Vec<LigneDActivite> = (2023..=2025)
        .flat_map(|y| {
            [
                act(A, y, dec!(5)),
                act(B, y, dec!(89.99)),
                exo(None, y, dec!(5.01)),
            ]
        })
        .collect();
    assert!(!caduc_avec(&l, &T()));
    // Solde non ventilé négatif : le majorant ne retire rien → caduc.
    let l: Vec<LigneDActivite> = (2023..=2025)
        .flat_map(|y| {
            [
                act(A, y, dec!(5)),
                act(B, y, dec!(100)),
                LigneDActivite {
                    debit: dec!(5),
                    credit: Decimal::ZERO,
                    ..exo(None, y, Decimal::ZERO)
                },
            ]
        })
        .collect();
    assert!(caduc_avec(&l, &T()));
}

#[test]
fn majorant_procedure_de_declaration() {
    let mut l = base_a_5();
    l.extend((2023..=2025).map(|y| proc_decl(y, dec!(10))));
    assert!(!caduc_avec(&l, &T()));
    // Sonde : sans lui → caduc.
    let l: Vec<LigneDActivite> = (2023..=2025)
        .flat_map(|y| [act(A, y, dec!(5)), act(B, y, dec!(95))])
        .collect();
    assert!(caduc_avec(&l, &T()));
}

#[test]
fn majorant_activite_de_taux_inconnu() {
    // C à 6, sans taux (ou d'une autre méthode) : A + C = 11 > 10 → pas caduc.
    let l: Vec<LigneDActivite> = (2023..=2025)
        .flat_map(|y| [act(A, y, dec!(5)), act(C, y, dec!(6)), act(B, y, dec!(89))])
        .collect();
    assert!(!caduc_avec(&l, &T()));
    let mut t = T().to_vec();
    t.push(taux(C, VatMethod::FlatRate, true, dec!(6.2)));
    assert!(!caduc_avec(&l, &t));
    // Sonde : C a un taux présent et différent → caduc.
    let mut t = T().to_vec();
    t.push(propre(C, dec!(2.1)));
    assert!(caduc_avec(&l, &t));
}

// --- année en cours --------------------------------------------------------------------

#[test]
fn annee_en_cours_jamais_comptee() {
    // 2026 en cours ; 2023 … 2025 au-delà → dès 2026 ; tableau 2023 … 2026.
    let p = calculer_parts(
        2026,
        &tdfn(2022, 2026, 2025),
        &par_annee(dec!(30), dec!(70)),
        &[],
        &[A, B],
    );
    assert!(p.avertissements.contains(&depassement(A, 2023, 2026)));
    assert_eq!(
        p.annees_du_tableau
            .iter()
            .map(|t| (t.annee, t.comptee))
            .collect::<Vec<_>>(),
        vec![(2023, true), (2024, true), (2025, true), (2026, false)]
    );
    assert_eq!(p.parts[0].par_annee.len(), 4);
    // 2026 en cours, 2024 … 2026 au-delà mais 2023 sous : rien.
    let mut l = vec![act(A, 2023, dec!(5)), act(B, 2023, dec!(95))];
    l.extend((2024..=2026).flat_map(|y| [act(A, y, dec!(30)), act(B, y, dec!(70))]));
    let p = calculer_parts(2026, &tdfn(2022, 2026, 2025), &l, &[], &[A, B]);
    assert!(!p.avertissements.iter().any(|w| matches!(w,
        AvertissementDePart::DepassementRegulier { activity_id, .. } if *activity_id == A)));
    // 2026 close, 2024 … 2026 au-delà → dès 2027.
    let p = calculer_parts(2026, &tdfn(2023, 2026, 2026), &l, &[], &[A, B]);
    assert!(p.avertissements.contains(&depassement(A, 2024, 2027)));
}

// --- rupture et méthode ------------------------------------------------------------------

#[test]
fn rupture_de_la_chaine() {
    let l = par_annee(dec!(30), dec!(70));
    for m in [Some(VatMethod::Effective), Some(VatMethod::FlatRate), None] {
        let mut an = tdfn(2023, 2025, 2025);
        an[1].methode = m;
        let p = calculer_parts(2025, &an, &l, &[], &[A, B]);
        assert!(p.avertissements.is_empty(), "{m:?}");
    }
    // Une année sans chiffre au milieu.
    let l: Vec<LigneDActivite> = par_annee(dec!(30), dec!(70))
        .into_iter()
        .filter(|x| x.annee != 2024)
        .collect();
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &l, &[], &[A, B]);
    assert!(p.avertissements.is_empty());
    // Une année absente (non réglée, non close) au milieu.
    let an: Vec<AnneeDActivites> = tdfn(2023, 2025, 2025)
        .into_iter()
        .filter(|a| a.annee != 2024)
        .collect();
    let p = calculer_parts(2025, &an, &par_annee(dec!(30), dec!(70)), &[], &[A, B]);
    assert!(p.avertissements.is_empty());
}

#[test]
fn au_taux_forfaitaire_parts_sans_avertissement() {
    let l = par_annee(dec!(30), dec!(70));
    let forfait = annees(2023, 2025, Some(VatMethod::FlatRate), 2025);
    let p = calculer_parts(2025, &forfait, &l, &[], &[A, B]);
    assert!(p.avertissements.is_empty());
    assert_eq!(p.parts[0].par_annee[2].part_pct, Some(dec!(30)));
    // Sonde positive : la même en TDFN.
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &l, &[], &[A, B]);
    assert!(p.avertissements.contains(&depassement(A, 2023, 2026)));
}

#[test]
fn ordre_des_avertissements() {
    // A au-delà sans taux, B sous le seuil avec taux propre (C le reste).
    let l: Vec<LigneDActivite> = (2023..=2025)
        .flat_map(|y| [act(A, y, dec!(30)), act(B, y, dec!(5)), act(C, y, dec!(65))])
        .collect();
    let t = [
        taux(A, VatMethod::NetTaxRate, false, dec!(6.2)),
        propre(B, dec!(4.3)),
        propre(C, dec!(2.1)),
    ];
    let p = calculer_parts(2025, &tdfn(2023, 2025, 2025), &l, &t, &[A, B, C]);
    assert_eq!(
        p.avertissements,
        vec![depassement(A, 2023, 2026), caduc(B, 2023, 2026)]
    );
    assert_eq!(
        p.avertissements[0].code(),
        "VAT_ACTIVITY_SHARE_ABOVE_THRESHOLD"
    );
    assert_eq!(p.avertissements[1].code(), "VAT_NET_RATE_LAPSED");
}
