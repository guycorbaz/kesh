//! Tests des règles de la fiche de bail (Story 80-1a, AC-7) : un cas par refus,
//! `rent_at` et `lease_state` à leurs bornes.

use super::*;
use rust_decimal_macros::dec;

fn d(y: i32, m: u32, j: u32) -> NaiveDate {
    NaiveDate::from_ymd_opt(y, m, j).unwrap()
}

fn rent(valid_from: NaiveDate, rent_amount: Decimal) -> RentEntry {
    RentEntry {
        valid_from,
        rent_amount,
    }
}

/// Une fiche valide : entrée le 1er avril 2024, deux lignes d'historique.
fn draft() -> LeaseDraft {
    LeaseDraft {
        object_label: "Appartement 3 pièces".into(),
        object_address: Some("Rue du Lac 4, 1000 Lausanne".into()),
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
        rents: vec![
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
        object_address: None,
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
        rents: vec![rent(d(2024, 4, 1), dec!(1500))],
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
}

// ---------------------------------------------------------------- champs

#[test]
fn libelle_vide_ou_blanc_refuse() {
    for label in ["", "   ", "\t"] {
        let f = LeaseDraft {
            object_label: label.into(),
            ..draft()
        };
        assert_eq!(
            refus(&f),
            LeaseRuleError::FieldInvalid {
                field: "objectLabel"
            },
            "{label:?}"
        );
    }
}

#[test]
fn libelle_trop_long_refuse_a_256_accepte_a_255() {
    let f = LeaseDraft {
        object_label: "é".repeat(255),
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()), "255 caractères (non octets)");
    let f = LeaseDraft {
        object_label: "a".repeat(256),
        ..draft()
    };
    assert_eq!(
        refus(&f),
        LeaseRuleError::FieldInvalid {
            field: "objectLabel"
        }
    );
}

#[test]
fn champs_texte_trop_longs_refuses() {
    type Muter = Box<dyn Fn(&mut LeaseDraft)>;
    let cas: [(&str, Muter); 6] = [
        (
            "objectAddress",
            Box::new(|f| f.object_address = Some("a".repeat(501))),
        ),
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
        object_address: Some("a".repeat(500)),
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
        rents: vec![rent(d(2024, 4, 1), dec!(1500))],
        ..draft()
    };
    assert_eq!(refus(&f), LeaseRuleError::EndBeforeStart);
}

#[test]
fn fin_egale_a_l_entree_acceptee() {
    let f = LeaseDraft {
        end_date: Some(d(2024, 4, 1)),
        rents: vec![rent(d(2024, 4, 1), dec!(1500))],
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
        rents: vec![],
        ..draft()
    };
    assert_eq!(refus(&f), LeaseRuleError::RentsEmpty);
}

#[test]
fn plus_de_120_lignes_refusees_120_acceptees() {
    let lignes = |n: usize| -> Vec<RentEntry> {
        (0..n)
            .map(|i| rent(d(2024, 4, 1) + chrono::Days::new(i as u64), dec!(1500)))
            .collect()
    };
    let f = LeaseDraft {
        rents: lignes(120),
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
    let f = LeaseDraft {
        rents: lignes(121),
        ..draft()
    };
    assert_eq!(refus(&f), LeaseRuleError::RentsTooMany);
}

#[test]
fn premiere_ligne_non_datee_de_l_entree_refusee() {
    // La plus ancienne ligne est datée après l'entrée.
    let f = LeaseDraft {
        rents: vec![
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
        rents: vec![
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
        rents: vec![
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
        rents: vec![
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
        rents: vec![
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
            rents: vec![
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
        rents: vec![rent(d(2024, 4, 1), dec!(1500.000))],
        reference_rate: Some(dec!(1.250)),
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
}

#[test]
fn loyer_au_plafond_accepte() {
    let f = LeaseDraft {
        rents: vec![rent(d(2024, 4, 1), dec!(1000000000))],
        ..draft()
    };
    assert_eq!(validate(&f), Ok(()));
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
            LeaseRuleError::DepositInconsistent,
            "LEASE_DEPOSIT_INCONSISTENT",
        ),
    ];
    for (e, code) in codes {
        assert_eq!(e.code(), code);
    }
}

// ---------------------------------------------------------------- rent_at

fn historique() -> Vec<RentEntry> {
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

#[test]
fn prochain_loyer_un_premier_du_mois_est_lui_meme() {
    assert_eq!(
        prochain_loyer_facturable(d(2024, 4, 1), None, d(2026, 12, 1)),
        Some(d(2026, 12, 1))
    );
}

#[test]
fn prochain_loyer_en_cours_de_mois_est_le_premier_du_mois_suivant() {
    assert_eq!(
        prochain_loyer_facturable(d(2024, 4, 1), None, d(2026, 12, 24)),
        Some(d(2027, 1, 1))
    );
    assert_eq!(
        prochain_loyer_facturable(d(2024, 4, 1), None, d(2026, 1, 31)),
        Some(d(2026, 2, 1))
    );
}

#[test]
fn prochain_loyer_d_un_bail_a_venir_est_le_premier_du_mois_de_l_entree() {
    // Entrée le 15 mars, aujourd'hui en janvier : le 1er mars.
    assert_eq!(
        prochain_loyer_facturable(d(2026, 3, 15), None, d(2026, 1, 10)),
        Some(d(2026, 3, 1))
    );
}

#[test]
fn prochain_loyer_aucun_si_la_fin_le_precede() {
    // Fin le 31 décembre, aujourd'hui le 24 : le bail sera terminé au 1er janvier.
    assert_eq!(
        prochain_loyer_facturable(d(2024, 4, 1), Some(d(2026, 12, 31)), d(2026, 12, 24)),
        None
    );
    // Bail terminé depuis longtemps.
    assert_eq!(
        prochain_loyer_facturable(d(2024, 4, 1), Some(d(2025, 3, 31)), d(2026, 12, 24)),
        None
    );
}

#[test]
fn prochain_loyer_si_la_fin_le_suit_ou_tombe_ce_jour() {
    // Fin le 15 janvier, aujourd'hui le 24 décembre : le 1er janvier se facture.
    assert_eq!(
        prochain_loyer_facturable(d(2024, 4, 1), Some(d(2027, 1, 15)), d(2026, 12, 24)),
        Some(d(2027, 1, 1))
    );
    // Fin le jour même du prochain loyer.
    assert_eq!(
        prochain_loyer_facturable(d(2024, 4, 1), Some(d(2027, 1, 1)), d(2026, 12, 24)),
        Some(d(2027, 1, 1))
    );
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
/// Seul « assujettie, effective, convenues » avec un défaut non utilisable rend
/// `code_required`.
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
        [None, None, None, None, None],
        [None, None, None, None, None],
        [None, None, None, None, None],
        [None, None, None, None, None],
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
    assert_eq!(lease_vat_code_issue(Some(&a_taux), None, None), None);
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
/// - le code imposable ordinaire, valide pour les trois méthodes, ne rend rien
///   en TDFN ni au forfait : le bail ne juge pas l'activité du code (la raison
///   « activité manquante » de la fonction commune ne sort pas du bail).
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
                    lease_vat_code_issue(Some(code), Some(statut), d),
                    attendus[i][j],
                    "statut « {nom_statut} », code « {nom_code} », {nom_defaut}"
                );
            }
        }
    }
    // Bail non facturable (aucun statut à juger) : rien, même au code désactivé.
    assert_eq!(lease_vat_code_issue(Some(&codes[4].1), None, None), None);
}
