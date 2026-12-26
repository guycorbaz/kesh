//! Tests de l'écriture de décompte (Story tva4b-1, AC-5 à AC-10 ; tests 1 à 10
//! de la fiche). Fixtures fictives : comptes et codes désignés par identifiant,
//! jamais par un numéro du plan suisse.

use std::collections::{BTreeMap, BTreeSet, HashMap};

use chrono::NaiveDate;
use rust_decimal::Decimal;
use rust_decimal_macros::dec;

use super::*;
use crate::accounting::freezes::{
    AccountFreeze, EtatEcriture, FiledVatReturn, GelFacts, Gesture, gels_from_facts, writer_refusal,
};
use crate::accounting::vat_codes::VatMethod;
use crate::accounting::vat_form::{
    CodeDuFormulaire, EntreeFormulaire, LigneCodeeLue, calculer_formulaire,
};
use crate::accounting::vat_form_generateur::{
    JEUX_DES_PROPRIETES, catalogue_de_codes, historique_suisse, ligne_de_fixture, reglage_effectif,
    taux_des_lignes, tirer_entree,
};
use crate::accounting::vat_lines::VatLineRole;
use crate::accounting::vat_returns::{
    EnteteFige, LigneInstantanee, VatReturnKind, instantane_du_formulaire,
};
use crate::accounting::vat_settings::Inscription;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn entete() -> EnteteFige {
    EnteteFige {
        uid: "CHE-109.322.551".into(),
        organisation_name: "Société de fixture SA".into(),
        generation_time: 1_765_000_000,
        product_version: "0.0.0-test".into(),
        text280: None,
    }
}

/// Comptes de fixture.
const TVA_DUE: i64 = 2200;
const IMPOT_PREALABLE: i64 = 1170;
const DECOMPTE: i64 = 2201;
const ARRONDI: i64 = 6999;

/// Une ligne d'instantané forgée.
fn ligne(
    account_id: i64,
    role: VatLineRole,
    form_box: Option<u16>,
    rate: Option<Decimal>,
    amount: Decimal,
) -> LigneInstantanee {
    LigneInstantanee {
        journal_entry_id: 1,
        journal_entry_line_id: 1,
        entry_number: 1,
        entry_date: d(2026, 8, 1),
        account_id,
        account_number: account_id.to_string(),
        vat_code_id: 1,
        vat_code: "F1".into(),
        rate_category: None,
        vat_role: role,
        line_amount: Decimal::ZERO,
        form_box,
        rate,
        amount,
        base_amount: Decimal::ZERO,
    }
}

/// Une vente imposable de 81 de TVA (chiffre de vente, avec taux) et un achat
/// de 40 d'impôt préalable (chiffre 400, sans taux).
fn vente_et_achat() -> Vec<LigneInstantanee> {
    vec![
        ligne(
            TVA_DUE,
            VatLineRole::Tax,
            Some(303),
            Some(dec!(8.1)),
            dec!(81),
        ),
        ligne(
            TVA_DUE,
            VatLineRole::Base,
            Some(303),
            Some(dec!(8.1)),
            Decimal::ZERO,
        ),
        ligne(IMPOT_PREALABLE, VatLineRole::Tax, Some(400), None, dec!(40)),
    ]
}

fn entree(
    mouvement: BTreeMap<i64, Decimal>,
    arrondi: Option<i64>,
    payable: Decimal,
    payable_rounded: Decimal,
) -> EntreeCible {
    EntreeCible {
        method: VatMethod::Effective,
        mouvement,
        compte_de_decompte: DECOMPTE,
        compte_d_arrondi: arrondi,
        payable,
        payable_rounded,
        comptes_sans_role_tva: BTreeSet::new(),
    }
}

fn somme(t: &BTreeMap<i64, Decimal>) -> Decimal {
    t.values().copied().sum()
}

// ---------------------------------------------------------------------------
// Test 1 — le mouvement d'une vente et d'un achat
// ---------------------------------------------------------------------------

#[test]
fn effectif_vente_et_achat() {
    let m = mouvement_declare_par_compte(&vente_et_achat());
    assert_eq!(
        m,
        BTreeMap::from([(TVA_DUE, dec!(81)), (IMPOT_PREALABLE, dec!(-40))])
    );
    let c = cible(&entree(m, None, dec!(41), dec!(41))).unwrap();
    assert_eq!(
        c.table,
        BTreeMap::from([
            (TVA_DUE, dec!(81)),
            (IMPOT_PREALABLE, dec!(-40)),
            (DECOMPTE, dec!(-41)),
        ])
    );
    assert_eq!(c.arrondi, Decimal::ZERO);
    assert!(c.avertissements.is_empty());
    let lignes = lignes_d_ecriture(&c.table, None, DECOMPTE);
    assert_eq!(
        lignes,
        vec![
            LigneProposee {
                account_id: IMPOT_PREALABLE,
                debit: Decimal::ZERO,
                credit: dec!(40)
            },
            LigneProposee {
                account_id: TVA_DUE,
                debit: dec!(81),
                credit: Decimal::ZERO
            },
            LigneProposee {
                account_id: DECOMPTE,
                debit: Decimal::ZERO,
                credit: dec!(41)
            },
        ]
    );
}

// ---------------------------------------------------------------------------
// Test 2 — l'invariant Σ mouvement = payable, sur le générateur
// ---------------------------------------------------------------------------

#[test]
fn invariant_somme_egale_payable() {
    let mut verifies = 0;
    for graine in 0..JEUX_DES_PROPRIETES {
        let e = tirer_entree(graine);
        let f = calculer_formulaire(&e);
        // Un montant hors de DECIMAL(19,4) n'a pas d'instantané : rien à poster.
        let Ok((i, lignes)) = instantane_du_formulaire(&f, &e.codes, entete()) else {
            continue;
        };
        let m = mouvement_declare_par_compte(&lignes);
        assert_eq!(
            somme(&m),
            i.totals.payable,
            "graine {graine} : Σ mouvement ≠ payable"
        );
        verifies += 1;
    }
    assert!(
        verifies > JEUX_DES_PROPRIETES / 2,
        "{verifies} jeux vérifiés"
    );
}

// ---------------------------------------------------------------------------
// Test 3 — rôles différés, lignes sans contribution, lignes de base
// ---------------------------------------------------------------------------

#[test]
fn roles_differes_jamais_comptes() {
    let lignes = vec![ligne(
        TVA_DUE,
        VatLineRole::TaxDeferred,
        Some(303),
        Some(dec!(8.1)),
        dec!(81),
    )];
    assert!(mouvement_declare_par_compte(&lignes).is_empty());
    let lignes = vec![ligne(
        TVA_DUE,
        VatLineRole::BaseDeferred,
        Some(303),
        Some(dec!(8.1)),
        dec!(81),
    )];
    assert!(mouvement_declare_par_compte(&lignes).is_empty());
}

#[test]
fn ligne_sans_contribution() {
    let lignes = vec![ligne(TVA_DUE, VatLineRole::Tax, None, None, dec!(12))];
    assert!(mouvement_declare_par_compte(&lignes).is_empty());
}

#[test]
fn ligne_base() {
    let lignes = vec![ligne(
        TVA_DUE,
        VatLineRole::Base,
        Some(303),
        Some(dec!(8.1)),
        dec!(1000),
    )];
    assert!(mouvement_declare_par_compte(&lignes).is_empty());
}

// ---------------------------------------------------------------------------
// Test 4 — une ligne de TVA étrangère n'est pas à l'instantané
// ---------------------------------------------------------------------------

#[test]
fn ligne_etrangere_absente() {
    let catalogue = catalogue_de_codes();
    // La vente normale suisse et la vente normale d'une autre juridiction.
    let suisse = catalogue
        .iter()
        .find(|c| {
            c.lu.jurisdiction.as_str() == "CH"
                && c.lu.rate_category.as_deref() == Some("normal")
                && c.lu.form_box.is_none()
                && c.lu.kind == crate::accounting::vat_codes::VatCodeKind::Sale
        })
        .unwrap()
        .id;
    let etrangere = catalogue
        .iter()
        .find(|c| c.lu.jurisdiction.as_str() != "CH")
        .unwrap()
        .id;
    let date = d(2024, 2, 1);
    let mut lignes: Vec<LigneCodeeLue> = vec![
        ligne_de_fixture(
            1,
            1,
            date,
            suisse,
            VatLineRole::Base,
            1,
            Decimal::ZERO,
            dec!(1000),
        ),
        ligne_de_fixture(
            2,
            1,
            date,
            suisse,
            VatLineRole::Tax,
            1,
            Decimal::ZERO,
            dec!(81),
        ),
        ligne_de_fixture(
            3,
            2,
            date,
            etrangere,
            VatLineRole::Tax,
            1,
            Decimal::ZERO,
            dec!(19),
        ),
    ];
    lignes[0].account_id = 3000;
    lignes[1].account_id = TVA_DUE;
    lignes[2].account_id = 7777;
    let codes: HashMap<i64, CodeDuFormulaire> = catalogue.into_iter().map(|c| (c.id, c)).collect();
    let taux = taux_des_lignes(&lignes, &codes);
    let e = EntreeFormulaire {
        reglage: reglage_effectif(2024),
        periode: crate::accounting::vat_form_generateur::periode_du_generateur(),
        inscriptions: vec![Inscription {
            id: None,
            du: d(2020, 1, 1),
            au: None,
        }],
        lignes,
        codes: codes.clone(),
        taux,
        historique_des_taux: historique_suisse(),
        aujourd_hui: d(2026, 3, 1),
        activites: Default::default(),
        taux_nets: Default::default(),
    };
    let f = calculer_formulaire(&e);
    let (_, lignes) = instantane_du_formulaire(&f, &codes, entete()).unwrap();
    assert!(lignes.iter().all(|l| l.account_id != 7777));
    let m = mouvement_declare_par_compte(&lignes);
    assert!(!m.contains_key(&7777));
    assert_eq!(m.get(&TVA_DUE), Some(&dec!(81)));
}

// ---------------------------------------------------------------------------
// Test 5 bis — une ligne de TVA passée sur le compte de décompte lui-même
// ---------------------------------------------------------------------------

#[test]
fn compte_de_decompte_dans_le_mouvement() {
    let m = BTreeMap::from([(TVA_DUE, dec!(81)), (DECOMPTE, dec!(10))]);
    let c = cible(&entree(m, None, dec!(91), dec!(91))).unwrap();
    assert_eq!(somme(&c.table), Decimal::ZERO, "écriture équilibrée");
    // m[s] = 10, contrepartie −91 : additionnées, −81.
    assert_eq!(c.table[&DECOMPTE], dec!(-81));
    assert!(
        c.avertissements
            .contains(&AvertissementDecompte::CompteSansRoleTva {
                account_id: DECOMPTE
            })
    );
    // Le solde créditeur du compte de décompte, grand livre compris (+10 déjà
    // passé au crédit par la ligne codée), vaut le montant payable.
    assert_eq!(-(c.table[&DECOMPTE] - dec!(10)), dec!(91));
}

#[test]
fn compte_sans_role_tva_averti() {
    let m = BTreeMap::from([(TVA_DUE, dec!(81)), (5555, dec!(-1))]);
    let mut e = entree(m, None, dec!(80), dec!(80));
    e.comptes_sans_role_tva = BTreeSet::from([5555]);
    let c = cible(&e).unwrap();
    assert_eq!(
        c.avertissements,
        vec![AvertissementDecompte::CompteSansRoleTva { account_id: 5555 }]
    );
    assert_eq!(c.table[&5555], dec!(-1), "la ligne le solde quand même");
}

// ---------------------------------------------------------------------------
// Test 5 — l'arrondi aux 5 centimes
// ---------------------------------------------------------------------------

#[test]
fn arrondi_cinq_centimes() {
    let m = BTreeMap::from([(TVA_DUE, dec!(123.42))]);
    let c = cible(&entree(m, Some(ARRONDI), dec!(123.42), dec!(123.40))).unwrap();
    assert_eq!(c.arrondi, dec!(-0.02));
    assert_eq!(c.table[&ARRONDI], dec!(-0.02));
    assert_eq!(c.table[&DECOMPTE], dec!(-123.40));
    assert_eq!(somme(&c.table), Decimal::ZERO);

    let m = BTreeMap::from([(TVA_DUE, dec!(123.43))]);
    let c = cible(&entree(m, Some(ARRONDI), dec!(123.43), dec!(123.45))).unwrap();
    assert_eq!(c.table[&ARRONDI], dec!(0.02));
    assert_eq!(c.table[&DECOMPTE], dec!(-123.45));

    let m = BTreeMap::from([(TVA_DUE, dec!(123.43))]);
    assert_eq!(
        cible(&entree(m, None, dec!(123.43), dec!(123.45))).unwrap_err(),
        RefusEcritureDeDecompte::CompteDArrondiManquant
    );

    // Arrondi nul sans compte : accepté, aucune ligne d'arrondi.
    let m = BTreeMap::from([(TVA_DUE, dec!(123.45))]);
    let c = cible(&entree(m, None, dec!(123.45), dec!(123.45))).unwrap();
    assert_eq!(c.table.len(), 2);
}

#[test]
fn arrondi_sur_un_compte_interdit_est_un_invariant() {
    let m = BTreeMap::from([(TVA_DUE, dec!(123.43))]);
    assert!(matches!(
        cible(&entree(
            m.clone(),
            Some(DECOMPTE),
            dec!(123.43),
            dec!(123.45)
        )),
        Err(RefusEcritureDeDecompte::Invariant(_))
    ));
    assert!(matches!(
        cible(&entree(m, Some(TVA_DUE), dec!(123.43), dec!(123.45))),
        Err(RefusEcritureDeDecompte::Invariant(_))
    ));
}

// ---------------------------------------------------------------------------
// Test 6 — un remboursement
// ---------------------------------------------------------------------------

#[test]
fn remboursement() {
    let m = BTreeMap::from([(TVA_DUE, dec!(10)), (IMPOT_PREALABLE, dec!(-50))]);
    let c = cible(&entree(m, None, dec!(-40), dec!(-40))).unwrap();
    assert_eq!(
        c.table[&DECOMPTE],
        dec!(40),
        "le compte de décompte au débit"
    );
    assert_eq!(montant_du_decompte(&c.table, DECOMPTE), dec!(-40));
}

#[test]
fn lignes_d_un_ecart() {
    let m = BTreeMap::from([(TVA_DUE, dec!(100))]);
    let mut e = entree(m, None, dec!(90), dec!(90));
    e.payable = dec!(90);
    let c = cible(&e).unwrap();
    assert_eq!(
        c.avertissements,
        vec![AvertissementDecompte::LignesEcartees {
            lines_total: dec!(100),
            payable: dec!(90)
        }]
    );
    assert_eq!(
        c.table[&DECOMPTE],
        dec!(-100),
        "la contrepartie suit les lignes"
    );
}

// ---------------------------------------------------------------------------
// Test 7 — les méthodes non servies
// ---------------------------------------------------------------------------

#[test]
fn methode_non_servie() {
    for method in [VatMethod::NetTaxRate, VatMethod::FlatRate] {
        let mut e = entree(BTreeMap::new(), None, Decimal::ZERO, Decimal::ZERO);
        e.method = method;
        let refus = cible(&e).unwrap_err();
        assert_eq!(refus, RefusEcritureDeDecompte::MethodeNonServie { method });
        assert_eq!(refus.as_str(), VAT_SETTLEMENT_METHOD_NOT_SERVED);
        assert_eq!(
            VAT_SETTLEMENT_METHOD_NOT_SERVED,
            "VAT_SETTLEMENT_METHOD_NOT_SERVED"
        );
    }
}

// ---------------------------------------------------------------------------
// Test 8 — le delta, cas du tableau d'AC-8
// ---------------------------------------------------------------------------

fn table(v: &[(i64, Decimal)]) -> BTreeMap<i64, Decimal> {
    v.iter().copied().collect()
}

#[test]
fn delta_initial_porte_tout() {
    let c = table(&[(TVA_DUE, dec!(81)), (DECOMPTE, dec!(-81))]);
    assert_eq!(delta(&c, &BTreeMap::new()), c);
}

#[test]
fn delta_r2_sur_r1_passee() {
    let r1 = table(&[(TVA_DUE, dec!(81)), (DECOMPTE, dec!(-81))]);
    let r2 = table(&[(TVA_DUE, dec!(100)), (DECOMPTE, dec!(-100))]);
    assert_eq!(
        delta(&r2, &r1),
        table(&[(TVA_DUE, dec!(19)), (DECOMPTE, dec!(-19))])
    );
}

#[test]
fn delta_r3_sur_r1_et_r2() {
    let r1 = table(&[(TVA_DUE, dec!(81)), (DECOMPTE, dec!(-81))]);
    let r2 = table(&[(TVA_DUE, dec!(100)), (DECOMPTE, dec!(-100))]);
    let r3 = table(&[(TVA_DUE, dec!(90)), (DECOMPTE, dec!(-90))]);
    // Déjà passé : r1 et le delta r2 − r1.
    let mut passe = r1.clone();
    for (k, v) in delta(&r2, &r1) {
        *passe.entry(k).or_default() += v;
    }
    assert_eq!(
        delta(&r3, &passe),
        table(&[(TVA_DUE, dec!(-10)), (DECOMPTE, dec!(10))])
    );
}

#[test]
fn delta_compte_d_arrondi_change() {
    let r1 = table(&[
        (TVA_DUE, dec!(81.02)),
        (ARRONDI, dec!(-0.02)),
        (DECOMPTE, dec!(-81)),
    ]);
    let r2 = table(&[
        (TVA_DUE, dec!(81.02)),
        (6998, dec!(-0.02)),
        (DECOMPTE, dec!(-81)),
    ]);
    assert_eq!(
        delta(&r2, &r1),
        table(&[(ARRONDI, dec!(0.02)), (6998, dec!(-0.02))])
    );
}

#[test]
fn delta_compte_de_decompte_change() {
    let r1 = table(&[(TVA_DUE, dec!(81)), (DECOMPTE, dec!(-81))]);
    let r2 = table(&[(TVA_DUE, dec!(81)), (2202, dec!(-81))]);
    let dl = delta(&r2, &r1);
    assert_eq!(dl, table(&[(DECOMPTE, dec!(81)), (2202, dec!(-81))]));
    assert_eq!(somme(&dl), Decimal::ZERO);
}

#[test]
fn delta_nul_est_vide() {
    let r1 = table(&[(TVA_DUE, dec!(81)), (DECOMPTE, dec!(-81))]);
    assert!(delta(&r1, &r1).is_empty());
    assert!(lignes_d_ecriture(&BTreeMap::new(), None, DECOMPTE).is_empty());
}

// ---------------------------------------------------------------------------
// Test 9 — la date proposée
// ---------------------------------------------------------------------------

fn exercice(du: NaiveDate, au: NaiveDate, clos: bool) -> ExerciceDeDate {
    ExerciceDeDate {
        start_date: du,
        end_date: au,
        closed: clos,
    }
}

fn contraintes() -> ContraintesDeDate {
    ContraintesDeDate {
        books_locked_through: None,
        exercices: vec![
            exercice(d(2026, 1, 1), d(2026, 12, 31), false),
            exercice(d(2027, 1, 1), d(2027, 12, 31), false),
        ],
        gels: Vec::new(),
    }
}

#[test]
fn date_proposee_fin_libre() {
    let p = date_proposee(d(2026, 9, 30), &contraintes()).unwrap();
    assert_eq!(
        p,
        DateProposee {
            date: d(2026, 9, 30),
            deplacee: None
        }
    );
}

#[test]
fn date_proposee_verrou() {
    let mut c = contraintes();
    c.books_locked_through = Some(d(2026, 9, 30));
    let p = date_proposee(d(2026, 9, 30), &c).unwrap();
    assert_eq!(p.date, d(2026, 10, 1));
    assert_eq!(
        p.deplacee,
        Some(MotifDeDeplacement::PeriodLocked {
            through: d(2026, 9, 30)
        })
    );
}

#[test]
fn date_proposee_exercice_clos() {
    let mut c = contraintes();
    c.exercices[0].closed = true;
    let p = date_proposee(d(2026, 12, 31), &c).unwrap();
    assert_eq!(p.date, d(2027, 1, 1));
    assert_eq!(p.deplacee, Some(MotifDeDeplacement::FiscalYearClosed));
}

#[test]
fn date_proposee_exercice_posterieur_clos() {
    let mut c = contraintes();
    c.exercices[1].closed = true;
    assert_eq!(date_proposee(d(2026, 9, 30), &c), None);
}

#[test]
fn date_proposee_gel_d_un_compte() {
    let mut c = contraintes();
    c.gels = vec![(
        TVA_DUE,
        AccountFreeze {
            full_through: None,
            amounts_through: Some(d(2026, 10, 15)),
        },
    )];
    let p = date_proposee(d(2026, 9, 30), &c).unwrap();
    assert_eq!(p.date, d(2026, 10, 16));
    assert_eq!(
        p.deplacee,
        Some(MotifDeDeplacement::AccountFrozen {
            account_id: TVA_DUE,
            through: d(2026, 10, 15)
        })
    );
}

#[test]
fn date_proposee_sans_exercice() {
    let c = ContraintesDeDate {
        books_locked_through: None,
        exercices: vec![exercice(d(2027, 1, 1), d(2027, 12, 31), false)],
        gels: Vec::new(),
    };
    let p = date_proposee(d(2026, 9, 30), &c).unwrap();
    assert_eq!(p.date, d(2027, 1, 1));
    assert_eq!(p.deplacee, Some(MotifDeDeplacement::NoFiscalYear));
}

#[test]
fn date_proposee_aucune_apres_les_bornes() {
    let mut c = contraintes();
    c.books_locked_through = Some(d(2027, 12, 31));
    assert_eq!(date_proposee(d(2026, 9, 30), &c), None);
}

#[test]
fn date_proposee_le_plus_fort_a_la_fin() {
    // Verrou et exercice clos à la fois : l'exercice clos est le plus fort.
    let mut c = contraintes();
    c.exercices[0].closed = true;
    c.books_locked_through = Some(d(2027, 1, 10));
    let p = date_proposee(d(2026, 12, 31), &c).unwrap();
    assert_eq!(p.date, d(2027, 1, 11));
    assert_eq!(p.deplacee, Some(MotifDeDeplacement::FiscalYearClosed));
}

#[test]
fn le_decompte_depose_ne_deplace_rien_par_le_moteur_reel() {
    // Une écriture sans ligne codée, datée de la fin d'une période déposée :
    // `VatPeriodFiled` laisse les montants permis (le moteur des gels le dit).
    let facts = GelFacts {
        vat_returns_filed: vec![FiledVatReturn {
            id: 1,
            period_start: d(2026, 7, 1),
            period_end: d(2026, 9, 30),
            annual: false,
            filed_at: d(2026, 10, 5).and_hms_opt(10, 0, 0).unwrap(),
        }],
        ..GelFacts::default()
    };
    let comptes = [TVA_DUE, DECOMPTE];
    let gels = gels_from_facts(
        &facts,
        EtatEcriture {
            date: d(2026, 9, 30),
            account_ids: &comptes,
            coded: false,
        },
    );
    assert!(!gels.is_empty(), "le gel de la période existe");
    assert_eq!(writer_refusal(&gels, Gesture::Amounts), None);
    // Et la date proposée n'en tient pas compte.
    assert_eq!(
        date_proposee(d(2026, 9, 30), &contraintes())
            .unwrap()
            .deplacee,
        None
    );
}

// ---------------------------------------------------------------------------
// Test 10 — le libellé
// ---------------------------------------------------------------------------

#[test]
fn libelle_initial() {
    assert_eq!(
        libelle(
            VatReturnKind::Initial,
            d(2026, 7, 1),
            d(2026, 9, 30),
            2026,
            1
        ),
        "Décompte TVA du 01.07.2026 au 30.09.2026"
    );
}

#[test]
fn libelle_rectificatif() {
    assert_eq!(
        libelle(
            VatReturnKind::Correction,
            d(2026, 7, 1),
            d(2026, 9, 30),
            2026,
            2
        ),
        "Décompte TVA rectificatif n° 2 du 01.07.2026 au 30.09.2026"
    );
}

#[test]
fn libelle_concordance() {
    let l = libelle(
        VatReturnKind::Annual,
        d(2026, 1, 1),
        d(2026, 12, 31),
        2026,
        1,
    );
    assert_eq!(l, "Concordance annuelle TVA 2026");
    assert!(l.chars().count() <= 500);
}

#[test]
fn lignes_dans_l_ordre_stable() {
    let t = table(&[
        (DECOMPTE, dec!(-81.02)),
        (ARRONDI, dec!(0.02)),
        (9000, dec!(5)),
        (TVA_DUE, dec!(76)),
    ]);
    let ordre: Vec<i64> = lignes_d_ecriture(&t, Some(ARRONDI), DECOMPTE)
        .into_iter()
        .map(|l| l.account_id)
        .collect();
    assert_eq!(ordre, vec![TVA_DUE, 9000, ARRONDI, DECOMPTE]);
}
