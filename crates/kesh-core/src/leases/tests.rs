//! Tests des règles de la fiche de bail (Story 80-1a, AC-7) : un cas par refus,
//! `rent_at` et `lease_state` à leurs bornes.

use super::*;
use rust_decimal_macros::dec;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn rent(valid_from: NaiveDate, rent_amount: Decimal) -> AmountEntry {
    AmountEntry {
        valid_from,
        rent_amount,
        charges_regime: ChargesRegime::Included,
        charges_amount: None,
    }
}

/// Une fiche valide : entrée le 1er avril 2024, deux lignes d'historique.
fn draft() -> LeaseDraft {
    LeaseDraft {
        start_date: d(2024, 4, 1),
        fixed_term: false,
        end_date: None,
        due_terms: Some("payable d'avance le 1er du mois".into()),
        notice_months: Some(3),
        termination_terms: Some("pour la fin d'un mois, sauf décembre".into()),
        reference_rate: Some(dec!(1.75)),
        cpi_at_signature: Some("107.1 (base déc. 2020)".into()),
        deposit_held: true,
        deposit_amount: Some(dec!(4500.00)),
        deposit_bank: Some("Banque cantonale".into()),
        deposit_date: Some(d(2024, 3, 15)),
        remark: Some("Clés remises le 31 mars".into()),
        billing_months: 1,
        billing_anchor_month: 1,
        amounts: vec![
            rent(d(2024, 4, 1), dec!(1500.00)),
            rent(d(2025, 4, 1), dec!(1550.00)),
        ],
    }
}

fn refus(draft: &LeaseDraft) -> LeaseRuleError {
    validate(draft).expect_err("refus attendu")
}

#[test]
fn une_fiche_complete_est_acceptee() {
    assert_eq!(validate(&draft()), Ok(()));
}

#[test]
fn une_fiche_minimale_est_acceptee() {
    let f = LeaseDraft {
        due_terms: None,
        notice_months: None,
        termination_terms: None,
        reference_rate: None,
        cpi_at_signature: None,
        deposit_held: false,
        deposit_amount: None,
        deposit_bank: None,
        deposit_date: None,
        remark: None,
        amounts: vec![rent(d(2024, 4, 1), dec!(1500))],
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
}

// ---------------------------------------------------------------- champs

#[test]
fn champs_texte_trop_longs_refuses() {
    type Muter = Box<dyn Fn(&mut LeaseDraft)>;
    let cas: [(&str, Muter); 5] = [
        (
            "dueTerms",
            Box::new(|f| f.due_terms = Some("a".repeat(256))),
        ),
        (
            "terminationTerms",
            Box::new(|f| f.termination_terms = Some("a".repeat(256))),
        ),
        (
            "cpiAtSignature",
            Box::new(|f| f.cpi_at_signature = Some("a".repeat(65))),
        ),
        (
            "depositBank",
            Box::new(|f| f.deposit_bank = Some("a".repeat(256))),
        ),
        ("remark", Box::new(|f| f.remark = Some("a".repeat(2001)))),
    ];
    for (field, muter) in cas {
        let mut f = draft();
        muter(&mut f);
        assert_eq!(refus(&f), LeaseRuleError::FieldInvalid { field }, "{field}");
    }
}

#[test]
fn champs_texte_a_leur_borne_acceptes() {
    let f = LeaseDraft {
        due_terms: Some("a".repeat(255)),
        termination_terms: Some("a".repeat(255)),
        cpi_at_signature: Some("a".repeat(64)),
        deposit_bank: Some("a".repeat(255)),
        remark: Some("a".repeat(2000)),
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
}

#[test]
fn echeance_de_plus_de_255_caracteres_refusee() {
    let f = LeaseDraft {
        due_terms: Some("trimestriellement d'avance ".repeat(10)),
        ..draft()
    };
    assert!(f.due_terms.as_ref().unwrap().chars().count() > 255);
    assert_eq!(
        refus(&f),
        LeaseRuleError::FieldInvalid { field: "dueTerms" }
    );
}

#[test]
fn preavis_hors_de_0_a_24_refuse() {
    for n in [-1, 25, 1000] {
        let f = LeaseDraft {
            notice_months: Some(n),
            ..draft()
        };
        assert_eq!(
            refus(&f),
            LeaseRuleError::FieldInvalid {
                field: "noticeMonths"
            },
            "{n}"
        );
    }
    for n in [0, 24] {
        let f = LeaseDraft {
            notice_months: Some(n),
            ..draft()
        };
        assert_eq!(validate(&f), Ok(()), "{n}");
    }
}

#[test]
fn taux_de_reference_hors_bornes_ou_a_trois_decimales_refuse() {
    for t in [dec!(-0.01), dec!(20.01), dec!(1.255)] {
        let f = LeaseDraft {
            reference_rate: Some(t),
            ..draft()
        };
        assert_eq!(
            refus(&f),
            LeaseRuleError::FieldInvalid {
                field: "referenceRate"
            },
            "{t}"
        );
    }
    for t in [dec!(0), dec!(20), dec!(1.25)] {
        let f = LeaseDraft {
            reference_rate: Some(t),
            ..draft()
        };
        assert_eq!(validate(&f), Ok(()), "{t}");
    }
}

// ---------------------------------------------------------------- dates

#[test]
fn fin_avant_l_entree_refusee() {
    let f = LeaseDraft {
        end_date: Some(d(2024, 3, 31)),
        amounts: vec![rent(d(2024, 4, 1), dec!(1500))],
        ..draft()
    };
    assert_eq!(refus(&f), LeaseRuleError::EndBeforeStart);
}

#[test]
fn fin_egale_a_l_entree_acceptee() {
    let f = LeaseDraft {
        end_date: Some(d(2024, 4, 1)),
        amounts: vec![rent(d(2024, 4, 1), dec!(1500))],
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
}

#[test]
fn duree_fixe_sans_fin_refusee() {
    let f = LeaseDraft {
        fixed_term: true,
        end_date: None,
        ..draft()
    };
    assert_eq!(refus(&f), LeaseRuleError::FixedTermWithoutEnd);
}

#[test]
fn duree_fixe_avec_fin_acceptee() {
    let f = LeaseDraft {
        fixed_term: true,
        end_date: Some(d(2026, 3, 31)),
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
}

// ---------------------------------------------------------------- historique

#[test]
fn historique_vide_refuse() {
    let f = LeaseDraft {
        amounts: vec![],
        ..draft()
    };
    assert_eq!(refus(&f), LeaseRuleError::RentsEmpty);
}

#[test]
fn plus_de_120_lignes_refusees_120_acceptees() {
    let lignes = |n: usize| -> Vec<AmountEntry> {
        (0..n)
            .map(|i| rent(d(2024, 4, 1) + chrono::Days::new(i as u64), dec!(1500)))
            .collect()
    };
    let f = LeaseDraft {
        amounts: lignes(120),
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
    let f = LeaseDraft {
        amounts: lignes(121),
        ..draft()
    };
    assert_eq!(refus(&f), LeaseRuleError::RentsTooMany);
}

#[test]
fn premiere_ligne_non_datee_de_l_entree_refusee() {
    // La plus ancienne ligne est datée après l'entrée.
    let f = LeaseDraft {
        amounts: vec![
            rent(d(2025, 4, 1), dec!(1550)),
            rent(d(2024, 5, 1), dec!(1500)),
        ],
        ..draft()
    };
    assert_eq!(
        refus(&f),
        LeaseRuleError::FirstRentNotAtStart {
            rent_index: 1,
            valid_from: d(2024, 5, 1)
        }
    );
}

#[test]
fn ligne_datee_avant_l_entree_refusee() {
    let f = LeaseDraft {
        amounts: vec![
            rent(d(2024, 4, 1), dec!(1500)),
            rent(d(2024, 3, 1), dec!(1400)),
        ],
        ..draft()
    };
    assert_eq!(
        refus(&f),
        LeaseRuleError::FirstRentNotAtStart {
            rent_index: 1,
            valid_from: d(2024, 3, 1)
        }
    );
}

#[test]
fn premiere_ligne_jugee_sur_les_dates_non_sur_la_position() {
    // La ligne de l'entrée vient en second dans la liste : acceptée.
    let f = LeaseDraft {
        amounts: vec![
            rent(d(2025, 4, 1), dec!(1550)),
            rent(d(2024, 4, 1), dec!(1500)),
        ],
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
}

#[test]
fn deux_lignes_a_la_meme_date_refusees() {
    let f = LeaseDraft {
        amounts: vec![
            rent(d(2024, 4, 1), dec!(1500)),
            rent(d(2025, 4, 1), dec!(1550)),
            rent(d(2025, 4, 1), dec!(1560)),
        ],
        ..draft()
    };
    assert_eq!(
        refus(&f),
        LeaseRuleError::RentDateDuplicate {
            rent_index: 2,
            valid_from: d(2025, 4, 1)
        }
    );
}

#[test]
fn ligne_datee_apres_la_fin_refusee() {
    let f = LeaseDraft {
        end_date: Some(d(2025, 3, 31)),
        amounts: vec![
            rent(d(2024, 4, 1), dec!(1500)),
            rent(d(2025, 4, 1), dec!(1550)),
        ],
        ..draft()
    };
    assert_eq!(
        refus(&f),
        LeaseRuleError::RentAfterEnd {
            rent_index: 1,
            valid_from: d(2025, 4, 1)
        }
    );
}

#[test]
fn ligne_datee_du_jour_de_la_fin_acceptee() {
    let f = LeaseDraft {
        end_date: Some(d(2025, 4, 1)),
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
}

#[test]
fn loyer_nul_negatif_trop_grand_ou_a_trois_decimales_refuse() {
    for montant in [dec!(0), dec!(-1), dec!(1000000000.01), dec!(1500.005)] {
        let f = LeaseDraft {
            amounts: vec![
                rent(d(2024, 4, 1), dec!(1500)),
                rent(d(2025, 4, 1), montant),
            ],
            ..draft()
        };
        assert_eq!(
            refus(&f),
            LeaseRuleError::AmountInvalid {
                rent_index: 1,
                valid_from: d(2025, 4, 1)
            },
            "{montant}"
        );
    }
}

/// Les décimales se jugent sur la valeur, non sur l'écriture : `1500.000` vaut
/// deux décimales.
#[test]
fn loyer_a_zeros_non_significatifs_accepte() {
    let f = LeaseDraft {
        amounts: vec![rent(d(2024, 4, 1), dec!(1500.000))],
        reference_rate: Some(dec!(1.250)),
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
}

#[test]
fn loyer_au_plafond_accepte() {
    let f = LeaseDraft {
        amounts: vec![rent(d(2024, 4, 1), dec!(1000000000))],
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
}

// ---------------------------------------------------------------- charges

/// Une fiche dont la seconde ligne porte ce régime et ce montant de charges.
fn avec_charges(regime: ChargesRegime, montant: Option<Decimal>) -> LeaseDraft {
    let mut f = draft();
    f.amounts[1].charges_regime = regime;
    f.amounts[1].charges_amount = montant;
    f
}

/// M6 — la base connaît quatre régimes, cette version n'en offre que deux ; le
/// refus prime sur le jugement du montant.
#[test]
fn forfait_et_acompte_refuses() {
    for regime in [ChargesRegime::Flat, ChargesRegime::Advance] {
        for montant in [None, Some(dec!(150))] {
            assert_eq!(
                refus(&avec_charges(regime, montant)),
                LeaseRuleError::ChargesRegimeNotAvailable {
                    rent_index: 1,
                    regime
                }
            );
        }
    }
    for regime in [ChargesRegime::Included, ChargesRegime::Statement] {
        assert_eq!(validate(&avec_charges(regime, None)), Ok(()));
    }
}

#[test]
fn montant_de_charges_sans_regime_refuse() {
    for regime in [ChargesRegime::Included, ChargesRegime::Statement] {
        for montant in [dec!(0), dec!(150)] {
            assert_eq!(
                refus(&avec_charges(regime, Some(montant))),
                LeaseRuleError::AmountFieldInvalid {
                    field: "chargesAmount",
                    rent_index: 1
                }
            );
        }
    }
}

#[test]
fn regimes_lus_par_leur_nom_exact() {
    for (nom, regime) in [
        ("included", ChargesRegime::Included),
        ("flat", ChargesRegime::Flat),
        ("advance", ChargesRegime::Advance),
        ("statement", ChargesRegime::Statement),
    ] {
        assert_eq!(ChargesRegime::parse(nom), Some(regime));
        assert_eq!(regime.as_str(), nom);
    }
    for inconnu in ["", "Included", "forfait"] {
        assert_eq!(ChargesRegime::parse(inconnu), None, "{inconnu:?}");
    }
}

// ---------------------------------------------------------------- périodicité

#[test]
fn periodicite_hors_liste_refusee() {
    for mois in [-1, 0, 2, 4, 13, 24] {
        let f = LeaseDraft {
            billing_months: mois,
            ..draft()
        };
        assert_eq!(
            refus(&f),
            LeaseRuleError::FieldInvalid {
                field: "billingMonths"
            },
            "{mois}"
        );
    }
    for ancrage in [-1, 0, 13] {
        let f = LeaseDraft {
            billing_anchor_month: ancrage,
            ..draft()
        };
        assert_eq!(
            refus(&f),
            LeaseRuleError::FieldInvalid {
                field: "billingAnchorMonth"
            },
            "{ancrage}"
        );
    }
    for mois in [1, 3, 6, 12] {
        for ancrage in [1, 12] {
            let f = LeaseDraft {
                billing_months: mois,
                billing_anchor_month: ancrage,
                ..draft()
            };
            assert_eq!(validate(&f), Ok(()), "{mois}, {ancrage}");
        }
    }
}

#[test]
fn grille_trimestre_ancre_en_fevrier() {
    // Février, mai, août, novembre : janvier tient à la période de novembre.
    for jour in [d(2026, 11, 1), d(2026, 12, 15), d(2027, 1, 31)] {
        assert_eq!(
            periode_de_la_grille(jour, 3, 2),
            (d(2026, 11, 1), d(2027, 1, 31)),
            "{jour}"
        );
    }
    assert_eq!(
        periode_de_la_grille(d(2027, 2, 1), 3, 2),
        (d(2027, 2, 1), d(2027, 4, 30))
    );
}

#[test]
fn grille_trimestre_ancre_en_janvier() {
    assert_eq!(
        periode_de_la_grille(d(2027, 3, 31), 3, 1),
        (d(2027, 1, 1), d(2027, 3, 31))
    );
    // Un trimestre ancré en octobre est le même.
    assert_eq!(
        periode_de_la_grille(d(2027, 3, 31), 3, 10),
        (d(2027, 1, 1), d(2027, 3, 31))
    );
}

#[test]
fn grille_semestre_ancre_en_juillet() {
    assert_eq!(
        periode_de_la_grille(d(2027, 6, 30), 6, 7),
        (d(2027, 1, 1), d(2027, 6, 30))
    );
    assert_eq!(
        periode_de_la_grille(d(2027, 7, 1), 6, 7),
        (d(2027, 7, 1), d(2027, 12, 31))
    );
}

#[test]
fn grille_annuelle_ancree_en_octobre() {
    assert_eq!(
        periode_de_la_grille(d(2027, 9, 30), 12, 10),
        (d(2026, 10, 1), d(2027, 9, 30))
    );
    assert_eq!(
        periode_de_la_grille(d(2027, 10, 1), 12, 10),
        (d(2027, 10, 1), d(2028, 9, 30))
    );
}

#[test]
fn grille_mensuelle_et_fevrier_bissextile() {
    for ancrage in 1..=12 {
        assert_eq!(
            periode_de_la_grille(d(2028, 2, 10), 1, ancrage),
            (d(2028, 2, 1), d(2028, 2, 29))
        );
    }
    assert_eq!(
        periode_de_la_grille(d(2028, 2, 10), 3, 12),
        (d(2027, 12, 1), d(2028, 2, 29))
    );
}

// ---------------------------------------------------------------- garantie

#[test]
fn garantie_decochee_avec_montant_banque_ou_date_refusee() {
    let base = LeaseDraft {
        deposit_held: false,
        deposit_amount: None,
        deposit_bank: None,
        deposit_date: None,
        ..draft()
    };
    assert_eq!(validate(&base), Ok(()));
    let cas = [
        LeaseDraft {
            deposit_amount: Some(dec!(100)),
            ..base.clone()
        },
        LeaseDraft {
            deposit_bank: Some("Banque".into()),
            ..base.clone()
        },
        LeaseDraft {
            deposit_date: Some(d(2024, 3, 1)),
            ..base.clone()
        },
    ];
    for f in cas {
        assert_eq!(refus(&f), LeaseRuleError::DepositInconsistent);
    }
}

#[test]
fn garantie_cochee_sans_details_acceptee() {
    let f = LeaseDraft {
        deposit_held: true,
        deposit_amount: None,
        deposit_bank: None,
        deposit_date: None,
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
}

#[test]
fn montant_de_garantie_hors_bornes_refuse() {
    for montant in [dec!(-0.01), dec!(1000000000.01), dec!(100.001)] {
        let f = LeaseDraft {
            deposit_amount: Some(montant),
            ..draft()
        };
        assert_eq!(
            refus(&f),
            LeaseRuleError::FieldInvalid {
                field: "depositAmount"
            },
            "{montant}"
        );
    }
    let f = LeaseDraft {
        deposit_amount: Some(dec!(0)),
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
}

#[test]
fn chaque_refus_porte_son_code() {
    let codes = [
        (
            LeaseRuleError::FieldInvalid { field: "remark" },
            "LEASE_FIELD_INVALID",
        ),
        (LeaseRuleError::EndBeforeStart, "LEASE_END_BEFORE_START"),
        (
            LeaseRuleError::FixedTermWithoutEnd,
            "LEASE_FIXED_TERM_WITHOUT_END",
        ),
        (LeaseRuleError::RentsEmpty, "LEASE_RENTS_EMPTY"),
        (LeaseRuleError::RentsTooMany, "LEASE_RENTS_TOO_MANY"),
        (
            LeaseRuleError::AmountFieldInvalid {
                field: "chargesAmount",
                rent_index: 0,
            },
            "LEASE_FIELD_INVALID",
        ),
        (
            LeaseRuleError::ChargesRegimeNotAvailable {
                rent_index: 0,
                regime: ChargesRegime::Flat,
            },
            "LEASE_CHARGES_REGIME_NOT_AVAILABLE",
        ),
        (
            LeaseRuleError::DepositInconsistent,
            "LEASE_DEPOSIT_INCONSISTENT",
        ),
    ];
    for (e, code) in codes {
        assert_eq!(e.code(), code);
    }
}

// ---------------------------------------------------------------- rent_at

fn historique() -> Vec<AmountEntry> {
    vec![
        rent(d(2024, 4, 1), dec!(1500)),
        rent(d(2025, 4, 1), dec!(1550)),
        rent(d(2026, 1, 1), dec!(1600)),
    ]
}

#[test]
fn rent_at_avant_l_entree_rend_rien() {
    assert_eq!(rent_at(&historique(), d(2024, 3, 31)), None);
}

#[test]
fn rent_at_le_jour_de_l_entree_rend_la_premiere_ligne() {
    assert_eq!(
        rent_at(&historique(), d(2024, 4, 1)),
        Some(rent(d(2024, 4, 1), dec!(1500)))
    );
}

#[test]
fn rent_at_entre_deux_lignes_rend_la_precedente() {
    assert_eq!(
        rent_at(&historique(), d(2025, 3, 31)),
        Some(rent(d(2024, 4, 1), dec!(1500)))
    );
}

#[test]
fn rent_at_le_jour_d_une_seconde_ligne_rend_cette_ligne() {
    assert_eq!(
        rent_at(&historique(), d(2025, 4, 1)),
        Some(rent(d(2025, 4, 1), dec!(1550)))
    );
}

#[test]
fn rent_at_apres_la_derniere_rend_la_derniere() {
    assert_eq!(
        rent_at(&historique(), d(2030, 1, 1)),
        Some(rent(d(2026, 1, 1), dec!(1600)))
    );
}

#[test]
fn rent_at_est_indifferent_a_l_ordre() {
    let mut desordre = historique();
    desordre.reverse();
    desordre.swap(0, 1);
    for jour in [d(2024, 4, 1), d(2025, 4, 1), d(2025, 6, 1), d(2027, 1, 1)] {
        assert_eq!(
            rent_at(&desordre, jour),
            rent_at(&historique(), jour),
            "{jour}"
        );
    }
}

#[test]
fn rent_at_d_un_historique_vide_rend_rien() {
    assert_eq!(rent_at(&[], d(2025, 1, 1)), None);
}

// ---------------------------------------------------------------- lease_state

#[test]
fn etat_la_veille_de_l_entree_est_a_venir() {
    assert_eq!(
        lease_state(d(2024, 4, 1), Some(d(2025, 3, 31)), d(2024, 3, 31)),
        LeaseState::Upcoming
    );
}

#[test]
fn etat_le_jour_de_l_entree_est_en_cours() {
    assert_eq!(
        lease_state(d(2024, 4, 1), Some(d(2025, 3, 31)), d(2024, 4, 1)),
        LeaseState::Current
    );
}

#[test]
fn etat_le_jour_de_la_fin_est_en_cours() {
    assert_eq!(
        lease_state(d(2024, 4, 1), Some(d(2025, 3, 31)), d(2025, 3, 31)),
        LeaseState::Current
    );
}

#[test]
fn etat_le_lendemain_de_la_fin_est_termine() {
    assert_eq!(
        lease_state(d(2024, 4, 1), Some(d(2025, 3, 31)), d(2025, 4, 1)),
        LeaseState::Ended
    );
}

#[test]
fn etat_sans_fin_reste_en_cours() {
    assert_eq!(
        lease_state(d(2024, 4, 1), None, d(2099, 12, 31)),
        LeaseState::Current
    );
}

#[test]
fn valeurs_de_l_etat() {
    assert_eq!(LeaseState::Upcoming.as_str(), "upcoming");
    assert_eq!(LeaseState::Current.as_str(), "current");
    assert_eq!(LeaseState::Ended.as_str(), "ended");
    assert_eq!(LeaseState::Archived.as_str(), "archived");
}

// ============================================================
// Story 80-1c — le prochain loyer facturable et l'avertissement du code TVA
// ============================================================

use crate::accounting::juridiction::Juridiction;
use crate::accounting::vat_codes::{MethodSet, VatCodeKind, VatMethod};
use crate::accounting::vat_lines::CodeLu;
use crate::accounting::vat_settings::{
    Inscription, MotifNonAssujetti, ReglageAnnee, StatutTva, VatConsideration, VatPeriodicity,
};

/// Le prochain loyer d'un bail mensuel ; l'ancrage, sans effet, n'est pas 1.
fn mensuel(debut: NaiveDate, fin: Option<NaiveDate>, jour: NaiveDate) -> Option<NaiveDate> {
    prochain_loyer_facturable(&calendrier(debut, fin, 1, 5), jour)
}

#[test]
fn prochain_loyer_un_premier_du_mois_est_lui_meme() {
    assert_eq!(
        mensuel(d(2024, 4, 1), None, d(2026, 12, 1)),
        Some(d(2026, 12, 1))
    );
}

#[test]
fn prochain_loyer_en_cours_de_mois_est_le_premier_du_mois_suivant() {
    assert_eq!(
        mensuel(d(2024, 4, 1), None, d(2026, 12, 24)),
        Some(d(2027, 1, 1))
    );
    assert_eq!(
        mensuel(d(2024, 4, 1), None, d(2026, 1, 31)),
        Some(d(2026, 2, 1))
    );
}

#[test]
fn prochain_loyer_d_un_bail_a_venir_est_le_premier_du_mois_de_l_entree() {
    // Entrée le 15 mars, aujourd'hui en janvier : le 1er mars.
    assert_eq!(
        mensuel(d(2026, 3, 15), None, d(2026, 1, 10)),
        Some(d(2026, 3, 1))
    );
}

#[test]
fn prochain_loyer_aucun_si_la_fin_le_precede() {
    // Fin le 31 décembre, aujourd'hui le 24 : le bail sera terminé au 1er janvier.
    assert_eq!(
        mensuel(d(2024, 4, 1), Some(d(2026, 12, 31)), d(2026, 12, 24)),
        None
    );
    // Bail terminé depuis longtemps.
    assert_eq!(
        mensuel(d(2024, 4, 1), Some(d(2025, 3, 31)), d(2026, 12, 24)),
        None
    );
}

#[test]
fn prochain_loyer_si_la_fin_le_suit_ou_tombe_ce_jour() {
    // Fin le 15 janvier, aujourd'hui le 24 décembre : le 1er janvier se facture.
    assert_eq!(
        mensuel(d(2024, 4, 1), Some(d(2027, 1, 15)), d(2026, 12, 24)),
        Some(d(2027, 1, 1))
    );
    // Fin le jour même du prochain loyer.
    assert_eq!(
        mensuel(d(2024, 4, 1), Some(d(2027, 1, 1)), d(2026, 12, 24)),
        Some(d(2027, 1, 1))
    );
}

/// L'ancrage d'un bail mensuel est sans effet.
#[test]
fn prochain_loyer_d_un_bail_mensuel_inchange() {
    for ancrage in 1..=12 {
        for (jour, attendu) in [
            (d(2026, 12, 1), d(2026, 12, 1)),
            (d(2026, 12, 24), d(2027, 1, 1)),
        ] {
            assert_eq!(
                prochain_loyer_facturable(&calendrier(d(2024, 4, 15), None, 1, ancrage), jour),
                Some(attendu)
            );
        }
    }
}

#[test]
fn prochain_loyer_trimestriel_saute_au_trimestre() {
    for (jour, attendu) in [
        (d(2027, 1, 1), d(2027, 1, 1)),
        (d(2027, 1, 2), d(2027, 4, 1)),
        (d(2027, 3, 31), d(2027, 4, 1)),
    ] {
        assert_eq!(
            prochain_loyer_facturable(&calendrier(d(2024, 4, 1), None, 3, 1), jour),
            Some(attendu),
            "{jour}"
        );
    }
    assert_eq!(
        prochain_loyer_facturable(&calendrier(d(2024, 4, 1), None, 12, 10), d(2026, 12, 24)),
        Some(d(2027, 10, 1))
    );
}

/// D8 — la première période, écourtée, commence au mois de l'entrée ; la
/// suivante reprend la grille.
#[test]
fn prochain_loyer_d_une_entree_en_cours_de_periode() {
    let entree = d(2027, 2, 15);
    for (jour, attendu) in [
        (d(2026, 12, 24), d(2027, 2, 1)),
        (d(2027, 1, 20), d(2027, 2, 1)),
        (d(2027, 2, 1), d(2027, 2, 1)),
        (d(2027, 2, 2), d(2027, 4, 1)),
    ] {
        assert_eq!(
            prochain_loyer_facturable(&calendrier(entree, None, 3, 1), jour),
            Some(attendu),
            "{jour}"
        );
    }
}

#[test]
fn prochain_loyer_aucun_si_la_fin_le_precede_au_trimestre() {
    // Une fin en mars : la période d'avril ne commence pas.
    let prochain =
        |fin| prochain_loyer_facturable(&calendrier(d(2024, 4, 1), Some(fin), 3, 1), d(2027, 1, 2));
    assert_eq!(prochain(d(2027, 3, 31)), None);
    assert_eq!(prochain(d(2027, 4, 1)), Some(d(2027, 4, 1)));
}

fn code_lu(kind: VatCodeKind, categorie: Option<&str>, active: bool) -> CodeLu {
    CodeLu {
        kind,
        jurisdiction: Juridiction::CH,
        rate_category: categorie.map(str::to_string),
        methods: MethodSet::ALL,
        active,
        deductible_pct: dec!(100),
        form_box: None,
        reverse_charge: false,
    }
}

fn assujetti(method: VatMethod, consideration: VatConsideration) -> StatutTva {
    StatutTva::Assujetti {
        inscription: Inscription {
            id: Some(1),
            du: d(2020, 1, 1),
            au: None,
        },
        reglage: ReglageAnnee {
            year: 2027,
            method,
            periodicity: VatPeriodicity::Yearly,
            consideration,
            received_authorized_on: None,
            afc_reference: None,
            prices_include_vat: false,
            round_payable_to_5ct: false,
        },
    }
}

#[test]
fn valeurs_de_l_avertissement() {
    assert_eq!(LeaseVatCodeIssue::Inactive.as_str(), "inactive");
    assert_eq!(LeaseVatCodeIssue::NotRegistered.as_str(), "not_registered");
    assert_eq!(LeaseVatCodeIssue::YearNotSet.as_str(), "year_not_set");
    assert_eq!(
        LeaseVatCodeIssue::NotValidForMethod.as_str(),
        "not_valid_for_method"
    );
    assert_eq!(LeaseVatCodeIssue::CodeRequired.as_str(), "code_required");
}

/// AC-9 — la matrice « bail sans code » : sept statuts × cinq défauts, chaque
/// case à son attendu **littéral** (jamais calculé par `service_documents_codes`).
/// Une année dont les documents s'écrivent codés rend `code_required` avec un défaut
/// non utilisable : toute année assujettie, sauf la TDFN et le forfait en reçu.
#[test]
fn matrice_du_bail_sans_code() {
    use VatConsideration::{Agreed, Received};
    use VatMethod::{Effective, FlatRate, NetTaxRate};
    let requis = Some(LeaseVatCodeIssue::CodeRequired);

    let statuts: [(&str, StatutTva); 8] = [
        (
            "hors inscription",
            StatutTva::NonAssujetti {
                motif: MotifNonAssujetti::HorsInscription,
            },
        ),
        (
            "année non réglée",
            StatutTva::NonAssujetti {
                motif: MotifNonAssujetti::AnneeNonReglee,
            },
        ),
        ("effective, convenues", assujetti(Effective, Agreed)),
        ("effective, reçues", assujetti(Effective, Received)),
        ("TDFN, convenues", assujetti(NetTaxRate, Agreed)),
        ("TDFN, reçues", assujetti(NetTaxRate, Received)),
        ("forfaitaire, convenues", assujetti(FlatRate, Agreed)),
        ("forfaitaire, reçues", assujetti(FlatRate, Received)),
    ];
    let sans_categorie = code_lu(VatCodeKind::Sale, None, true);
    let desactive = code_lu(VatCodeKind::Sale, None, false);
    let a_taux = code_lu(VatCodeKind::Sale, Some("normal"), true);
    let achat = code_lu(VatCodeKind::Purchase, None, true);
    let defauts: [(&str, Option<&CodeLu>); 5] = [
        ("absent", None),
        ("actif sans catégorie", Some(&sans_categorie)),
        ("désactivé", Some(&desactive)),
        ("d'une catégorie de taux", Some(&a_taux)),
        ("d'achat", Some(&achat)),
    ];
    // Une ligne par statut, une colonne par défaut, dans l'ordre ci-dessus.
    let attendus: [[Option<LeaseVatCodeIssue>; 5]; 8] = [
        [None, None, None, None, None],
        [None, None, None, None, None],
        [requis, None, requis, requis, requis],
        [requis, None, requis, requis, requis],
        [requis, None, requis, requis, requis],
        [None, None, None, None, None],
        [requis, None, requis, requis, requis],
        [None, None, None, None, None],
    ];
    for (i, (nom_statut, statut)) in statuts.iter().enumerate() {
        for (j, (nom_defaut, defaut)) in defauts.iter().enumerate() {
            assert_eq!(
                lease_vat_code_issue(None, Some(statut), *defaut),
                attendus[i][j],
                "statut « {nom_statut} », défaut « {nom_defaut} »"
            );
        }
    }
}

/// Un bail non facturable (archivé, terminé : aucun statut à juger) ne porte
/// aucun avertissement, quel que soit le défaut.
#[test]
fn bail_non_facturable_sans_avertissement() {
    assert_eq!(lease_vat_code_issue(None, None, None), None);
    let a_taux = code_lu(VatCodeKind::Sale, Some("normal"), true);
    assert_eq!(
        lease_vat_code_issue(Some((&a_taux, true)), None, None),
        None
    );
}

// ------------------------------------------------------------
// Story 80-1c, T7 — le bail codé
// ------------------------------------------------------------

/// Un code de vente suisse à la catégorie, au chiffre, aux méthodes et à l'état
/// donnés.
fn code_de_vente(
    categorie: Option<&str>,
    form_box: Option<u16>,
    methods: MethodSet,
    active: bool,
) -> CodeLu {
    CodeLu {
        form_box,
        methods,
        ..code_lu(VatCodeKind::Sale, categorie, active)
    }
}

/// AC-9 — la matrice « bail codé » : huit statuts × cinq codes, chaque case à
/// son attendu **littéral** (jamais calculé par `premier_refus_de_fond`).
///
/// - un code désactivé rend `inactive` partout (premier rang) ;
/// - un code qui impose la TVA rend `not_registered` hors inscription et
///   `year_not_set` quand l'année n'est pas réglée ; le code des loyers exclus
///   (sans catégorie) ne rend rien ;
/// - un code dont les méthodes n'admettent pas celle de l'année rend
///   `not_valid_for_method` ; de même l'option (chiffre 205) en TDFN et au taux
///   forfaitaire, quelles que soient ses méthodes ;
/// - le code imposable ordinaire, valide pour les trois méthodes, ne rend rien en
///   TDFN ni au forfait s'il a une activité ; sans activité, `not_valid_for_method`
///   en contre-prestations convenues, et lui seul.
#[test]
fn matrice_du_bail_code() {
    use LeaseVatCodeIssue::{Inactive, NotRegistered, NotValidForMethod, YearNotSet};
    use VatConsideration::{Agreed, Received};
    use VatMethod::{Effective, FlatRate, NetTaxRate};

    let statuts: [(&str, StatutTva); 8] = [
        (
            "hors inscription",
            StatutTva::NonAssujetti {
                motif: MotifNonAssujetti::HorsInscription,
            },
        ),
        (
            "année non réglée",
            StatutTva::NonAssujetti {
                motif: MotifNonAssujetti::AnneeNonReglee,
            },
        ),
        ("effective, convenues", assujetti(Effective, Agreed)),
        ("effective, reçues", assujetti(Effective, Received)),
        ("TDFN, convenues", assujetti(NetTaxRate, Agreed)),
        ("TDFN, reçues", assujetti(NetTaxRate, Received)),
        ("forfaitaire, convenues", assujetti(FlatRate, Agreed)),
        ("forfaitaire, reçues", assujetti(FlatRate, Received)),
    ];
    let codes: [(&str, CodeLu); 5] = [
        (
            "exclu (230)",
            code_de_vente(None, Some(230), MethodSet::ALL, true),
        ),
        (
            "option (205)",
            code_de_vente(Some("normal"), Some(205), MethodSet::ALL, true),
        ),
        (
            "imposable ordinaire",
            code_de_vente(Some("normal"), None, MethodSet::ALL, true),
        ),
        (
            "imposable, méthode effective seule",
            code_de_vente(Some("normal"), None, MethodSet::EFFECTIVE, true),
        ),
        (
            "option désactivée",
            code_de_vente(Some("normal"), Some(205), MethodSet::ALL, false),
        ),
    ];
    let inactif = Some(Inactive);
    let non_inscrit = Some(NotRegistered);
    let annee = Some(YearNotSet);
    let methode = Some(NotValidForMethod);
    // Une ligne par statut, une colonne par code, dans l'ordre ci-dessus.
    let attendus: [[Option<LeaseVatCodeIssue>; 5]; 8] = [
        [None, non_inscrit, non_inscrit, non_inscrit, inactif],
        [None, annee, annee, annee, inactif],
        [None, None, None, None, inactif],
        [None, None, None, None, inactif],
        [None, methode, None, methode, inactif],
        [None, methode, None, methode, inactif],
        [None, methode, None, methode, inactif],
        [None, methode, None, methode, inactif],
    ];
    // Le défaut du compte du loyer ne compte pas pour un bail codé.
    let defaut = code_lu(VatCodeKind::Sale, None, true);
    for (i, (nom_statut, statut)) in statuts.iter().enumerate() {
        for (j, (nom_code, code)) in codes.iter().enumerate() {
            for (nom_defaut, d) in [("sans défaut", None), ("avec défaut", Some(&defaut))] {
                assert_eq!(
                    lease_vat_code_issue(Some((code, true)), Some(statut), d),
                    attendus[i][j],
                    "statut « {nom_statut} », code « {nom_code} », {nom_defaut}"
                );
                // Sans activité, seul change l'imposable ordinaire (2) en TDFN (4) et
                // au forfait (6), contre-prestations convenues.
                let sans_activite = if j == 2 && (i == 4 || i == 6) {
                    methode
                } else {
                    attendus[i][j]
                };
                assert_eq!(
                    lease_vat_code_issue(Some((code, false)), Some(statut), d),
                    sans_activite,
                    "statut « {nom_statut} », code « {nom_code} » sans activité, {nom_defaut}"
                );
            }
        }
    }
    // Bail non facturable (aucun statut à juger) : rien, même au code désactivé.
    assert_eq!(
        lease_vat_code_issue(Some((&codes[4].1, true)), None, None),
        None
    );
}

// ------------------------------------------------ Story 80-5a : la période facturée

fn calendrier(
    debut: NaiveDate,
    fin: Option<NaiveDate>,
    billing_months: i8,
    anchor: i8,
) -> CalendrierDuBail {
    CalendrierDuBail {
        debut,
        fin,
        billing_months,
        anchor,
    }
}

/// D14 : trimestre civil, entrée le 15.02 — la première période va du 01.02 au
/// 31.03, la suivante est le trimestre d'avril.
#[test]
fn trimestre_civil_entree_en_fevrier_commence_en_fevrier() {
    let bail = calendrier(d(2027, 2, 15), None, 3, 1);
    let premiere = Some((d(2027, 2, 1), d(2027, 3, 31)));
    assert_eq!(periode_du_bail(&bail, d(2027, 1, 1)), None);
    assert_eq!(periode_du_bail(&bail, d(2027, 2, 1)), premiere);
    assert_eq!(periode_du_bail(&bail, d(2027, 3, 1)), premiere);
    assert_eq!(
        periode_du_bail(&bail, d(2027, 4, 1)),
        Some((d(2027, 4, 1), d(2027, 6, 30)))
    );
}

/// La dernière période s'arrête au dernier jour du mois de la sortie, que la fin
/// tombe au milieu du mois ou à son dernier jour.
#[test]
fn periode_bornee_au_mois_de_la_sortie() {
    for fin in [d(2027, 5, 15), d(2027, 5, 31)] {
        let bail = calendrier(d(2026, 1, 1), Some(fin), 3, 1);
        assert_eq!(
            periode_du_bail(&bail, d(2027, 4, 1)),
            Some((d(2027, 4, 1), d(2027, 5, 31))),
            "{fin}"
        );
        assert_eq!(periode_du_bail(&bail, d(2027, 6, 1)), None, "{fin}");
    }
}

#[test]
fn bail_fini_la_veille_du_1er_hors_du_mois() {
    let bail = calendrier(d(2026, 1, 1), Some(d(2027, 1, 31)), 1, 1);
    assert_eq!(periode_du_bail(&bail, d(2027, 2, 1)), None);
}

#[test]
fn bail_fini_le_1er_encore_facture() {
    let bail = calendrier(d(2026, 1, 1), Some(d(2027, 2, 1)), 1, 1);
    assert_eq!(
        periode_du_bail(&bail, d(2027, 2, 1)),
        Some((d(2027, 2, 1), d(2027, 2, 28)))
    );
}

/// Un jour quelconque du mois donne la même période que son 1er.
#[test]
fn periode_du_bail_ne_lit_que_le_mois() {
    let bail = calendrier(d(2026, 1, 1), None, 12, 10);
    assert_eq!(
        periode_du_bail(&bail, d(2027, 2, 19)),
        Some((d(2026, 10, 1), d(2027, 9, 30)))
    );
}

/// Une ligne par mois ; le loyer change au deuxième.
#[test]
fn trois_lignes_loyer_change_au_deuxieme_mois() {
    let amounts = [
        rent(d(2026, 1, 1), dec!(1500)),
        rent(d(2027, 2, 1), dec!(1550)),
    ];
    assert_eq!(
        lignes_de_la_periode(&amounts, d(2026, 1, 1), (d(2027, 1, 1), d(2027, 3, 31))),
        Ok(vec![
            LigneDeLoyer {
                debut: d(2027, 1, 1),
                fin: d(2027, 1, 31),
                loyer: dec!(1500)
            },
            LigneDeLoyer {
                debut: d(2027, 2, 1),
                fin: d(2027, 2, 28),
                loyer: dec!(1550)
            },
            LigneDeLoyer {
                debut: d(2027, 3, 1),
                fin: d(2027, 3, 31),
                loyer: dec!(1550)
            },
        ])
    );
}

/// Mois d'entrée : le loyer du jour de l'entrée (aucun ne vaut le 1er). Un loyer
/// qui change le lendemain ne compte qu'au mois suivant.
#[test]
fn loyer_du_jour_de_l_entree() {
    let amounts = [
        rent(d(2027, 2, 15), dec!(1500)),
        rent(d(2027, 2, 16), dec!(1600)),
    ];
    let lignes =
        lignes_de_la_periode(&amounts, d(2027, 2, 15), (d(2027, 2, 1), d(2027, 3, 31))).unwrap();
    let loyers: Vec<Decimal> = lignes.iter().map(|l| l.loyer).collect();
    assert_eq!(loyers, [dec!(1500), dec!(1600)]);
}

/// Forfait et acompte, possibles en base seulement : un refus typé, jamais une
/// ligne de moins. « Au décompte » se facture comme « comprises ».
#[test]
fn regime_non_servi_refuse_la_periode() {
    let periode = (d(2027, 1, 1), d(2027, 2, 28));
    for regime in [ChargesRegime::Flat, ChargesRegime::Advance] {
        let amounts = [
            rent(d(2026, 1, 1), dec!(1500)),
            AmountEntry {
                charges_regime: regime,
                charges_amount: Some(dec!(100)),
                ..rent(d(2027, 2, 1), dec!(1500))
            },
        ];
        assert_eq!(
            lignes_de_la_periode(&amounts, d(2026, 1, 1), periode),
            Err(LeaseRuleError::ChargesRegimeNotAvailable {
                rent_index: 1,
                regime
            })
        );
    }
    let decompte = [AmountEntry {
        charges_regime: ChargesRegime::Statement,
        ..rent(d(2026, 1, 1), dec!(1500))
    }];
    assert_eq!(
        lignes_de_la_periode(&decompte, d(2026, 1, 1), periode)
            .unwrap()
            .len(),
        2
    );
}

/// Un mois sans loyer en vigueur (possible en base seulement) : un refus typé.
#[test]
fn mois_sans_loyer_refuse_la_periode() {
    let periode = (d(2027, 1, 1), d(2027, 1, 31));
    assert_eq!(
        lignes_de_la_periode(&[], d(2027, 1, 1), periode),
        Err(LeaseRuleError::RentsEmpty)
    );
    assert_eq!(
        lignes_de_la_periode(&[rent(d(2027, 2, 1), dec!(1500))], d(2027, 1, 1), periode),
        Err(LeaseRuleError::FirstRentNotAtStart {
            rent_index: 0,
            valid_from: d(2027, 2, 1)
        })
    );
}

/// Rang 6 (Q5 ouverte, repli) : un code, quel qu'il soit, et plusieurs mois.
#[test]
fn plusieurs_mois_avec_code_refuse() {
    for code in [
        code_lu(VatCodeKind::Sale, Some("normal"), true),
        code_lu(VatCodeKind::Sale, None, true),
    ] {
        assert!(!facture_de_plusieurs_mois_admise(Some(&code), 2));
        assert!(!facture_de_plusieurs_mois_admise(Some(&code), 12));
    }
    assert!(facture_de_plusieurs_mois_admise(None, 12));
}

/// « Plusieurs mois » se compte sur la période réelle.
#[test]
fn trimestre_reduit_a_un_mois_admis() {
    let bail = calendrier(d(2026, 1, 1), Some(d(2027, 1, 20)), 3, 1);
    let periode = periode_du_bail(&bail, d(2027, 1, 1)).unwrap();
    let lignes =
        lignes_de_la_periode(&[rent(d(2026, 1, 1), dec!(1500))], bail.debut, periode).unwrap();
    assert_eq!(lignes.len(), 1);
    let code = code_lu(VatCodeKind::Sale, Some("normal"), true);
    assert!(facture_de_plusieurs_mois_admise(Some(&code), lignes.len()));
}
